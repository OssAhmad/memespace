use super::*;
use axum::{
    body::Body,
    extract::Query,
    http::{header, HeaderValue},
};
use fastcdc::v2020::StreamCDC;
use http_body_util::BodyExt;
use tokio::{io::AsyncWriteExt, time::timeout};

const MAX_UPLOAD: u64 = 2 * 1024 * 1024 * 1024;

fn asset(mime: &'static str, text: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
            ),
        ],
        text,
    )
        .into_response()
}

pub(super) fn routes(router: Router<Store>) -> Router<Store> {
    router
        .route(
            "/",
            get(|| async {
                asset(
                    "text/html; charset=utf-8",
                    include_str!("../../web/index.html"),
                )
            }),
        )
        .route(
            "/app.js",
            get(|| async {
                asset(
                    "text/javascript; charset=utf-8",
                    include_str!("../../web/app.js"),
                )
            }),
        )
        .route(
            "/style.css",
            get(|| async {
                asset(
                    "text/css; charset=utf-8",
                    include_str!("../../web/style.css"),
                )
            }),
        )
        .route("/v1/me", get(me))
        .route("/v1/repos", get(registry))
        .route("/v1/repos/{repo}/files", put(put_file))
        .route("/v1/repos/{repo}/revisions/{revision}/file", get(get_file))
}

#[derive(Serialize)]
struct Identity {
    mind: String,
    kind: Kind,
}

async fn me(State(store): State<Store>, h: HeaderMap) -> Api<Response> {
    let (mind, kind) = store.identity(&h)?;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(Identity { mind, kind }),
    )
        .into_response())
}

#[derive(Serialize)]
struct RepoRow {
    name: String,
    owner: String,
    head: Option<String>,
}

async fn registry(State(store): State<Store>) -> Api<Json<Vec<RepoRow>>> {
    tokio::task::spawn_blocking(move || {
        let root = store.root.join("repos");
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Json(Vec::new())),
            Err(e) => return Err(Fault::internal(e)),
        };
        let mut rows = Vec::new();
        for entry in entries {
            let item = entry.map_err(Fault::internal)?;
            if !item.file_type().map_err(Fault::internal)?.is_dir() {
                continue;
            }
            let Some(name) = item
                .file_name()
                .to_str()
                .filter(|n| slug(n))
                .map(str::to_owned)
            else {
                continue;
            };
            let metadata = item.path().join("repo.json");
            if !metadata.try_exists().map_err(Fault::internal)? {
                continue;
            }
            let repo: Repo = read_json(&metadata).map_err(Fault::internal)?;
            rows.push(RepoRow {
                name,
                owner: repo.owner,
                head: repo.head,
            });
        }
        rows.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Json(rows))
    })
    .await
    .map_err(Fault::internal)?
}

#[derive(Deserialize)]
struct Change {
    path: String,
    parent: Option<String>,
}

fn too_big() -> Fault {
    Fault(
        StatusCode::PAYLOAD_TOO_LARGE,
        "the current upload limit is 2 GiB per file".into(),
    )
}
fn stale_head() -> Fault {
    Fault::conflict("the repository changed; review its latest files, then retry")
}

async fn put_file(
    State(store): State<Store>,
    Route(name): Route<String>,
    Query(input): Query<Change>,
    h: HeaderMap,
    mut body: Body,
) -> Api<Json<Revision>> {
    portable_path(&input.path).map_err(Fault::bad)?;
    if input.parent.as_deref().is_some_and(|id| !is_hash(id)) {
        return Err(Fault::bad("invalid previous revision ID"));
    }
    let (path, repo) = store.owned(&name, &h)?;
    if repo.head != input.parent {
        return Err(stale_head());
    }
    let declared = h
        .get(header::CONTENT_LENGTH)
        .map(|v| {
            v.to_str()
                .ok()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or_else(|| Fault::bad("invalid Content-Length"))
        })
        .transpose()?;
    if declared.is_some_and(|len| len > MAX_UPLOAD) {
        return Err(too_big());
    }
    let permit = Arc::clone(&store.browser_uploads)
        .try_acquire_owned()
        .map_err(|_| {
            Fault(
                StatusCode::TOO_MANY_REQUESTS,
                "all upload slots are busy; retry this file shortly".into(),
            )
        })?;
    let staging = store.root.join("staging");
    fs::create_dir_all(&staging).map_err(Fault::internal)?;
    let temp = tempfile::NamedTempFile::new_in(&staging).map_err(Fault::internal)?;
    let mut slot = tokio::fs::File::from_std(temp.reopen().map_err(Fault::internal)?);
    let mut len = 0u64;
    let mut expected = blake3::Hasher::new();
    while let Some(frame) = timeout(std::time::Duration::from_secs(30), body.frame())
        .await
        .map_err(|_| {
            Fault(
                StatusCode::REQUEST_TIMEOUT,
                "upload stalled; retry the file".into(),
            )
        })?
    {
        let frame = frame.map_err(|_| Fault::bad("upload ended before the file was received"))?;
        if let Ok(bytes) = frame.into_data() {
            len += bytes.len() as u64;
            if len > MAX_UPLOAD {
                return Err(too_big());
            }
            expected.update(&bytes);
            slot.write_all(&bytes).await.map_err(Fault::internal)?;
        }
    }
    if declared.is_some_and(|size| size != len) {
        return Err(Fault::bad("incomplete upload"));
    }
    slot.flush().await.map_err(Fault::internal)?;
    drop(slot);
    let digest = expected.finalize().to_hex().to_string();

    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let old = input
            .parent
            .as_deref()
            .map(|id| read_revision(&path, id))
            .transpose()?;
        let mut manifest = old
            .as_ref()
            .map(|rev| rev.manifest.clone())
            .unwrap_or_else(|| Manifest {
                version: 1,
                dirs: Vec::new(),
                files: BTreeMap::new(),
            });
        // A manifest keyed by path is lossless for file contents; directories may be added for API clients.
        for (i, _) in input.path.match_indices('/') {
            let prefix = &input.path[..i];
            if !manifest.dirs.iter().any(|d| d == prefix) {
                manifest.dirs.push(prefix.to_owned());
            }
        }
        manifest.dirs.sort();
        let same_bytes = manifest
            .files
            .get(&input.path)
            .is_some_and(|old| old.len == len && old.hash == digest);
        if !same_bytes {
            let mut chunks = Vec::new();
            let mut read = 0u64;
            let mut verified = blake3::Hasher::new();
            let staged = temp.reopen().map_err(Fault::internal)?;
            for item in StreamCDC::new(staged, MIN as u32, AVG as u32, MAX as u32) {
                let item = item.map_err(Fault::internal)?;
                let hash = hash(&item.data);
                let file = path.join("chunks").join(&hash);
                if !file.try_exists().map_err(Fault::internal)? {
                    atomic_bytes(&file, &item.data).map_err(Fault::internal)?;
                } else {
                    let stored = fs::read(&file).map_err(Fault::internal)?;
                    if stored != item.data {
                        return Err(Fault::internal(
                            "stored chunk bytes did not match their digest",
                        ));
                    }
                }
                read += item.data.len() as u64;
                verified.update(&item.data);
                chunks.push(Chunk {
                    hash,
                    len: item.data.len() as u32,
                });
            }
            if read != len || verified.finalize().to_hex().as_str() != digest {
                return Err(Fault::internal("staged upload failed verification"));
            }
            manifest.files.insert(
                input.path,
                FileEntry {
                    len,
                    hash: digest,
                    chunks,
                },
            );
        }
        manifest.validate().map_err(Fault::bad)?;
        if serde_json::to_vec(&manifest)
            .map_err(Fault::internal)?
            .len()
            > MANIFEST_MAX - 512
        {
            return Err(Fault::bad("this revision exceeds the manifest size limit"));
        }
        let _lock = store.lock.lock().map_err(Fault::internal)?;
        let (_, mut latest) = store.owned(&name, &h)?;
        if latest.head != input.parent {
            return Err(stale_head());
        }
        if same_bytes {
            return Ok(Json(old.ok_or_else(Fault::missing)?));
        }
        Ok(Json(commit_revision(&path, &mut latest, manifest)?))
    })
    .await
    .map_err(Fault::internal)?
}

#[derive(Deserialize)]
struct Download {
    path: String,
}

async fn get_file(
    State(store): State<Store>,
    Route((name, id)): Route<(String, String)>,
    Query(query): Query<Download>,
) -> Api<Response> {
    portable_path(&query.path).map_err(Fault::bad)?;
    let (path, repo) = store.repo(&name)?;
    let revision = published_revision(&path, &repo, &id)?;
    let entry = revision
        .manifest
        .files
        .get(&query.path)
        .cloned()
        .ok_or_else(Fault::missing)?;
    let bytes = entry.len;
    let root = path.join("chunks");
    let stream = futures_util::stream::unfold(
        (entry.chunks.into_iter(), root),
        |(mut items, root)| async move {
            let item = items.next()?;
            let result = tokio::fs::read(root.join(&item.hash))
                .await
                .and_then(|data| {
                    if data.len() == item.len as usize && hash(&data) == item.hash {
                        Ok(Bytes::from(data))
                    } else {
                        Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "stored chunk could not be verified",
                        ))
                    }
                });
            Some((result, (items, root)))
        },
    );
    let filename = query
        .path
        .rsplit('/')
        .next()
        .unwrap_or("download")
        .as_bytes()
        .iter()
        .map(|&b| {
            if b.is_ascii_alphanumeric() || b".-_".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect::<String>();
    let mut response = Response::new(Body::from_stream(stream));
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(bytes));
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{filename}"))
            .map_err(Fault::internal)?,
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}

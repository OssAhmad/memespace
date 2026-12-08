use crate::{
    model::*,
    server::{revision_id, Draft, Missing, Session},
};
use anyhow::{bail, ensure, Context, Result};
use fastcdc::v2020::StreamCDC;
use reqwest::{
    blocking::{Client, Response},
    redirect::Policy,
    Url,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    time::Duration,
};
use walkdir::WalkDir;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Local {
    remote: String,
    repo: String,
    revision: String,
}

pub struct Remote {
    base: String,
    http: Client,
}

impl Remote {
    pub fn new(base: &str) -> Result<Self> {
        let url = Url::parse(base).context("invalid server URL")?;
        let local = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
        ensure!(
            url.scheme() == "https" || (url.scheme() == "http" && local),
            "use HTTPS for a non-local server"
        );
        ensure!(
            url.host().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none(),
            "invalid server URL"
        );
        let mut http = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(120))
            .redirect(Policy::none());
        if local {
            http = http.no_proxy();
        }
        Ok(Self {
            base: url.as_str().trim_end_matches('/').into(),
            http: http.build()?,
        })
    }
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }
    pub fn login(&self, invite: &str) -> Result<Session> {
        ensure!(is_hash(invite), "invalid invite code");
        Ok(ok(self
            .http
            .post(self.url("/v1/login"))
            .json(&serde_json::json!({"invite": invite}))
            .send()?)?
        .json()?)
    }

    pub fn publish(&self, root: &Path, name: &str, token: &str) -> Result<Revision> {
        ensure!(
            slug(name) && is_hash(token),
            "invalid repository name or missing access token"
        );
        let root = root.canonicalize().context("open folder to publish")?;
        ensure!(root.is_dir(), "expected a directory to publish");
        let meta = root.join(".memespace");
        safe_dir(&meta)?;
        let state = meta.join("state.json");
        let parent = if state.try_exists()? {
            ensure!(
                state.symlink_metadata()?.file_type().is_file(),
                "unsafe local state file"
            );
            let local: Local = read_json(&state)?;
            ensure!(
                local.repo == name && local.remote == self.base,
                "folder is already linked to a different repository"
            );
            Some(local.revision)
        } else {
            None
        };
        let cache = meta.join("chunks");
        safe_dir(&cache)?;
        let draft = Draft {
            parent,
            manifest: snapshot(&root, &cache)?,
        };
        ensure!(
            serde_json::to_vec(&draft)?.len() <= MANIFEST_MAX,
            "snapshot manifest exceeds the prototype limit"
        );
        let repo = format!("/v1/repos/{name}");
        ok(self.http.put(self.url(&repo)).bearer_auth(token).send()?)?;
        let missing: Missing = ok(self
            .http
            .post(self.url(&format!("{repo}/missing")))
            .bearer_auth(token)
            .json(&draft)
            .send()?)?
        .json()?;
        let indexed = draft.manifest.validate()?;
        let mut uploaded = 0u64;
        for digest in missing.hashes {
            let len = *indexed
                .get(&digest)
                .context("server requested a chunk outside this snapshot")?;
            let data = chunk(&cache, &digest, len)?;
            uploaded += u64::from(len);
            ok(self
                .http
                .put(self.url(&format!("{repo}/chunks/{digest}")))
                .bearer_auth(token)
                .body(data)
                .send()?)?;
        }
        let rev: Revision = ok(self
            .http
            .post(self.url(&format!("{repo}/revisions")))
            .bearer_auth(token)
            .json(&draft)
            .send()?)?
        .json()?;
        verify_revision(&rev)?;
        ensure!(
            rev.manifest == draft.manifest,
            "server revision did not match the submitted folder"
        );
        atomic_json(
            &state,
            &Local {
                remote: self.base.clone(),
                repo: name.into(),
                revision: rev.id.clone(),
            },
        )?;
        eprintln!("Uploaded {uploaded} new chunk bytes.");
        Ok(rev)
    }

    pub fn pull(&self, name: &str, revision: Option<&str>, destination: &Path) -> Result<Revision> {
        ensure!(slug(name), "invalid repository name");
        let suffix = if let Some(id) = revision {
            ensure!(is_hash(id), "use the full revision ID");
            format!("revisions/{id}")
        } else {
            "head".into()
        };
        let path = format!("/v1/repos/{name}");
        let rev: Revision = ok(self
            .http
            .get(self.url(&format!("{path}/{suffix}")))
            .send()?)?
        .json()?;
        verify_revision(&rev)?;
        if let Some(requested) = revision {
            ensure!(requested == rev.id, "server returned a different revision");
        }
        ensure!(
            !destination.try_exists()?,
            "destination already exists; choose a fresh folder"
        );
        fs::create_dir(destination).context("create a fresh checkout directory")?;
        let meta = destination.join(".memespace");
        let cache = meta.join("chunks");
        fs::create_dir_all(&cache)?;
        let chunks = rev.manifest.validate()?;
        for (digest, len) in chunks {
            let url = self.url(&format!("{path}/revisions/{}/chunks/{digest}", rev.id));
            let mut data = Vec::new();
            ok(self.http.get(url).send()?)?
                .take(u64::from(len) + 1)
                .read_to_end(&mut data)?;
            ensure!(
                data.len() == len as usize && hash(&data) == digest,
                "downloaded chunk is corrupt"
            );
            atomic_bytes(&cache.join(digest), &data)?;
        }
        for directory in &rev.manifest.dirs {
            fs::create_dir_all(destination.join(directory))?;
        }
        for (path, entry) in &rev.manifest.files {
            let f = destination.join(path);
            let mut out = OpenOptions::new().write(true).create_new(true).open(f)?;
            let mut hasher = blake3::Hasher::new();
            for c in &entry.chunks {
                let b = chunk(&cache, &c.hash, c.len)?;
                out.write_all(&b)?;
                hasher.update(&b);
            }
            ensure!(
                hasher.finalize().to_hex().as_str() == entry.hash,
                "restored file digest mismatch: {path}"
            );
        }
        atomic_json(
            &meta.join("state.json"),
            &Local {
                remote: self.base.clone(),
                repo: name.into(),
                revision: rev.id.clone(),
            },
        )?;
        Ok(rev)
    }
}

fn ok(resp: Response) -> Result<Response> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let mut body = Vec::new();
    resp.take(2048).read_to_end(&mut body)?;
    bail!(
        "server returned {status}: {}",
        String::from_utf8_lossy(&body)
    );
}
fn safe_dir(path: &Path) -> Result<()> {
    match path.symlink_metadata() {
        Ok(m) => ensure!(
            m.file_type().is_dir(),
            "unsafe directory: {}",
            path.display()
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::create_dir(path)?,
        Err(e) => return Err(e.into()),
    }
    Ok(())
}
fn chunk(cache: &Path, digest: &str, len: u32) -> Result<Vec<u8>> {
    ensure!(is_hash(digest), "invalid chunk digest");
    let path = cache.join(digest);
    ensure!(
        path.symlink_metadata()?.file_type().is_file(),
        "unsafe cached chunk"
    );
    let mut data = Vec::new();
    File::open(path)?
        .take(u64::from(len) + 1)
        .read_to_end(&mut data)?;
    ensure!(
        data.len() == len as usize && hash(&data) == digest,
        "cached chunk is corrupt"
    );
    Ok(data)
}
fn verify_revision(rev: &Revision) -> Result<()> {
    rev.manifest.validate()?;
    ensure!(
        slug(&rev.author) && rev.parent.as_deref().is_none_or(is_hash),
        "invalid revision metadata"
    );
    ensure!(
        rev.id == revision_id(&rev.parent, &rev.author, rev.created_unix, &rev.manifest)?,
        "revision digest mismatch"
    );
    Ok(())
}
fn snapshot(root: &Path, cache: &Path) -> Result<Manifest> {
    let mut manifest = Manifest {
        version: 1,
        dirs: Vec::new(),
        files: BTreeMap::new(),
    };
    let walk = WalkDir::new(root)
        .min_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !name.eq_ignore_ascii_case(".git")
                && !name.eq_ignore_ascii_case(".memespace")
                && !name.eq_ignore_ascii_case(".memespace-server")
        });
    for entry in walk {
        let entry = entry?;
        let rel = entry
            .path()
            .strip_prefix(root)?
            .iter()
            .map(|x| x.to_str().context("non-UTF-8 file name"))
            .collect::<Result<Vec<_>>>()?
            .join("/");
        portable_path(&rel)?;
        if entry.file_type().is_dir() {
            manifest.dirs.push(rel);
            continue;
        }
        ensure!(
            entry.file_type().is_file(),
            "links and special files are not tracked: {rel}"
        );
        ensure!(
            entry.path().canonicalize()?.starts_with(root),
            "file escaped the source folder: {rel}"
        );
        let file = File::open(entry.path())?;
        let before = file.metadata()?;
        let mut hasher = blake3::Hasher::new();
        let mut chunks = Vec::new();
        let mut len = 0u64;
        for item in StreamCDC::new(&file, MIN as u32, AVG as u32, MAX as u32) {
            let item = item?;
            let digest = hash(&item.data);
            let path = cache.join(&digest);
            if path.try_exists()? {
                chunk(cache, &digest, item.data.len() as u32)?;
            } else {
                atomic_bytes(&path, &item.data)?;
            }
            len += item.data.len() as u64;
            hasher.update(&item.data);
            chunks.push(Chunk {
                hash: digest,
                len: item.data.len() as u32,
            });
        }
        let after = file.metadata()?;
        ensure!(
            before.len() == len && after.len() == len && before.modified()? == after.modified()?,
            "file changed while reading: {rel}; retry"
        );
        manifest.files.insert(
            rel,
            FileEntry {
                len,
                hash: hasher.finalize().to_hex().to_string(),
                chunks,
            },
        );
    }
    manifest.dirs.sort();
    manifest.validate()?;
    Ok(manifest)
}

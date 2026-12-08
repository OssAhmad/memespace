use crate::model::*;
mod web;
use anyhow::{bail, ensure, Context, Result};
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path as Route, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    fs::{self, File, OpenOptions},
    io,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Mind {
    kind: Kind,
    token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Registry {
    minds: BTreeMap<String, Mind>,
    invites: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Repo {
    owner: String,
    head: Option<String>,
}

type ChunkIndex = Arc<BTreeMap<String, u32>>;
type ReadCache = VecDeque<(String, String, ChunkIndex)>;
#[derive(Clone)]
struct Store {
    root: PathBuf,
    lock: Arc<Mutex<()>>,
    readable: Arc<Mutex<ReadCache>>,
    browser_uploads: Arc<tokio::sync::Semaphore>,
}

#[derive(Debug)]
struct Fault(StatusCode, String);
type Api<T> = std::result::Result<T, Fault>;

impl IntoResponse for Fault {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}
impl Fault {
    fn bad(e: impl ToString) -> Self {
        Self(StatusCode::BAD_REQUEST, e.to_string())
    }
    fn missing() -> Self {
        Self(StatusCode::NOT_FOUND, "not found".into())
    }
    fn auth() -> Self {
        Self(
            StatusCode::UNAUTHORIZED,
            "invalid or revoked access token".into(),
        )
    }
    fn denied() -> Self {
        Self(
            StatusCode::FORBIDDEN,
            "only the repository owner can write".into(),
        )
    }
    fn conflict(s: &str) -> Self {
        Self(StatusCode::CONFLICT, s.into())
    }
    fn internal(e: impl std::fmt::Display) -> Self {
        eprintln!("storage error: {e}");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage operation failed".into(),
        )
    }
}
fn root_lock(root: &Path) -> Result<File> {
    fs::create_dir_all(root)?;
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join(".lock"))?;
    FileExt::try_lock_exclusive(&f)
        .context("storage is already in use; stop the server before offline administration")?;
    Ok(f)
}
fn load_registry(root: &Path) -> Result<Registry> {
    let path = root.join("minds.json");
    if path.try_exists()? {
        read_json(&path)
    } else {
        Ok(Registry::default())
    }
}
pub fn invite(root: &Path, name: &str, kind: Kind) -> Result<String> {
    let _guard = root_lock(root)?;
    ensure!(
        slug(name),
        "mind name must be 1–64 lowercase letters, digits, hyphens or underscores"
    );
    let mut reg = load_registry(root)?;
    if let Some(mind) = reg.minds.get(name) {
        ensure!(
            mind.kind == kind && mind.token.is_none(),
            "Mind already active or kind does not match"
        );
    } else {
        reg.minds.insert(name.into(), Mind { kind, token: None });
    }
    let code = random_token()?;
    reg.invites.retain(|_, v| v != name);
    reg.invites.insert(hash(code.as_bytes()), name.into());
    atomic_json(&root.join("minds.json"), &reg)?;
    Ok(code)
}
pub fn revoke(root: &Path, name: &str) -> Result<()> {
    let _guard = root_lock(root)?;
    let mut reg = load_registry(root)?;
    reg.minds.get_mut(name).context("unknown Mind")?.token = None;
    reg.invites.retain(|_, v| v != name);
    atomic_json(&root.join("minds.json"), &reg)
}

impl Store {
    fn repo_path(&self, name: &str) -> Api<PathBuf> {
        if !slug(name) {
            return Err(Fault::bad("invalid repository name"));
        }
        Ok(self.root.join("repos").join(name))
    }
    fn repo(&self, name: &str) -> Api<(PathBuf, Repo)> {
        let path = self.repo_path(name)?;
        let file = path.join("repo.json");
        if !file.try_exists().map_err(Fault::internal)? {
            return Err(Fault::missing());
        }
        Ok((path, read_json(&file).map_err(Fault::internal)?))
    }
    fn identity(&self, headers: &HeaderMap) -> Api<(String, Kind)> {
        let token = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .filter(|t| is_hash(t))
            .ok_or_else(Fault::auth)?;
        let digest = hash(token.as_bytes());
        let registry = load_registry(&self.root).map_err(Fault::internal)?;
        registry
            .minds
            .into_iter()
            .find(|(_, mind)| mind.token.as_deref() == Some(&digest))
            .map(|(name, mind)| (name, mind.kind))
            .ok_or_else(Fault::auth)
    }
    fn who(&self, headers: &HeaderMap) -> Api<String> {
        self.identity(headers).map(|(name, _)| name)
    }
    fn owned(&self, name: &str, headers: &HeaderMap) -> Api<(PathBuf, Repo)> {
        let author = self.who(headers)?;
        let (path, repo) = self.repo(name)?;
        if repo.owner != author {
            return Err(Fault::denied());
        }
        Ok((path, repo))
    }
}
#[derive(Deserialize)]
struct Login {
    invite: String,
}
#[derive(Serialize, Deserialize)]
pub struct Session {
    pub mind: String,
    pub kind: Kind,
    pub token: String,
}

async fn login(State(store): State<Store>, Json(input): Json<Login>) -> Api<Json<Session>> {
    let _lock = store.lock.lock().map_err(Fault::internal)?;
    if !is_hash(&input.invite) {
        return Err(Fault::auth());
    }
    let mut reg = load_registry(&store.root).map_err(Fault::internal)?;
    let name = reg
        .invites
        .remove(&hash(input.invite.as_bytes()))
        .ok_or_else(Fault::auth)?;
    let mind = reg.minds.get_mut(&name).ok_or_else(Fault::auth)?;
    if mind.token.is_some() {
        return Err(Fault::auth());
    }
    let kind = mind.kind;
    let token = random_token().map_err(Fault::internal)?;
    mind.token = Some(hash(token.as_bytes()));
    atomic_json(&store.root.join("minds.json"), &reg).map_err(Fault::internal)?;
    Ok(Json(Session {
        mind: name,
        kind,
        token,
    }))
}
async fn create(
    State(store): State<Store>,
    Route(name): Route<String>,
    h: HeaderMap,
) -> Api<StatusCode> {
    let _lock = store.lock.lock().map_err(Fault::internal)?;
    let author = store.who(&h)?;
    let path = store.repo_path(&name)?;
    let file = path.join("repo.json");
    if file.try_exists().map_err(Fault::internal)? {
        let existing: Repo = read_json(&file).map_err(Fault::internal)?;
        return if existing.owner == author {
            Ok(StatusCode::NO_CONTENT)
        } else {
            Err(Fault::conflict("repository name is already in use"))
        };
    }
    atomic_json(
        &file,
        &Repo {
            owner: author,
            head: None,
        },
    )
    .map_err(Fault::internal)?;
    Ok(StatusCode::CREATED)
}
#[derive(Serialize, Deserialize)]
pub struct Draft {
    pub parent: Option<String>,
    pub manifest: Manifest,
}
#[derive(Serialize, Deserialize)]
pub struct Missing {
    pub hashes: Vec<String>,
}

async fn missing(
    State(store): State<Store>,
    Route(name): Route<String>,
    h: HeaderMap,
    Json(draft): Json<Draft>,
) -> Api<Json<Missing>> {
    let (path, repo) = store.owned(&name, &h)?;
    if draft.parent != repo.head {
        if let Some(id) = &repo.head {
            let current = read_revision(&path, id)?;
            if current.parent == draft.parent && current.manifest == draft.manifest {
                return Ok(Json(Missing { hashes: Vec::new() }));
            }
        }
        return Err(Fault::conflict(
            "the repository changed; pull the latest revision before pushing",
        ));
    }
    let chunks = draft.manifest.validate().map_err(Fault::bad)?;
    let mut hashes = Vec::new();
    for (hash, len) in chunks {
        match fs::metadata(path.join("chunks").join(&hash)) {
            Ok(m) if m.len() == u64::from(len) => {}
            Ok(_) => return Err(Fault::bad("stored chunk length mismatch")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => hashes.push(hash),
            Err(e) => return Err(Fault::internal(e)),
        }
    }
    Ok(Json(Missing { hashes }))
}
async fn upload(
    State(store): State<Store>,
    Route((name, digest)): Route<(String, String)>,
    h: HeaderMap,
    data: Bytes,
) -> Api<StatusCode> {
    let (path, _) = store.owned(&name, &h)?;
    if !is_hash(&digest) || data.is_empty() || data.len() > MAX || hash(&data) != digest {
        return Err(Fault::bad("chunk size or digest did not match"));
    }
    let dest = path.join("chunks").join(&digest);
    if !dest.try_exists().map_err(Fault::internal)? {
        atomic_bytes(&dest, &data).map_err(Fault::internal)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

fn revision_file(path: &Path, id: &str) -> PathBuf {
    path.join("revisions").join(format!("{id}.json"))
}
fn read_revision(path: &Path, id: &str) -> Api<Revision> {
    if !is_hash(id) {
        return Err(Fault::bad("invalid revision ID"));
    }
    let f = revision_file(path, id);
    if !f.try_exists().map_err(Fault::internal)? {
        return Err(Fault::missing());
    }
    read_json(&f).map_err(Fault::internal)
}
pub fn revision_id(
    parent: &Option<String>,
    author: &str,
    created: u64,
    manifest: &Manifest,
) -> Result<String> {
    Ok(hash(&serde_json::to_vec(&(
        parent, author, created, manifest,
    ))?))
}
fn verify_file(path: &Path, f: &FileEntry) -> Result<()> {
    let mut hasher = blake3::Hasher::new();
    for c in &f.chunks {
        let data = fs::read(path.join("chunks").join(&c.hash)).context("missing chunk")?;
        ensure!(
            data.len() == c.len as usize && hash(&data) == c.hash,
            "chunk verification failed"
        );
        hasher.update(&data);
    }
    ensure!(
        hasher.finalize().to_hex().as_str() == f.hash,
        "file digest mismatch"
    );
    Ok(())
}

async fn publish(
    State(store): State<Store>,
    Route(name): Route<String>,
    h: HeaderMap,
    Json(draft): Json<Draft>,
) -> Api<Json<Revision>> {
    tokio::task::spawn_blocking(move || {
        let _lock = store.lock.lock().map_err(Fault::internal)?;
        let (path, mut repo) = store.owned(&name, &h)?;
        if draft.parent != repo.head {
            if let Some(id) = &repo.head {
                let current = read_revision(&path, id)?;
                if current.parent == draft.parent && current.manifest == draft.manifest {
                    return Ok(Json(current));
                }
            }
            return Err(Fault::conflict(
                "the repository changed; pull the latest revision before pushing",
            ));
        }
        draft.manifest.validate().map_err(Fault::bad)?;
        let parent = repo
            .head
            .as_deref()
            .map(|id| read_revision(&path, id))
            .transpose()?;
        if let Some(old) = parent.as_ref() {
            if old.manifest == draft.manifest {
                return Ok(Json(old.clone()));
            }
        }
        for (name, f) in &draft.manifest.files {
            if parent.as_ref().and_then(|p| p.manifest.files.get(name)) != Some(f) {
                verify_file(&path, f).map_err(Fault::bad)?;
            }
        }
        Ok(Json(commit_revision(&path, &mut repo, draft.manifest)?))
    })
    .await
    .map_err(Fault::internal)?
}

/// The caller holds the writer lock and has checked the expected head and content.
fn commit_revision(path: &Path, repo: &mut Repo, manifest: Manifest) -> Api<Revision> {
    let created_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(Fault::internal)?
        .as_secs();
    let id =
        revision_id(&repo.head, &repo.owner, created_unix, &manifest).map_err(Fault::internal)?;
    let revision = Revision {
        id: id.clone(),
        parent: repo.head.clone(),
        author: repo.owner.clone(),
        created_unix,
        manifest,
    };
    atomic_json(&revision_file(path, &id), &revision).map_err(Fault::internal)?;
    repo.head = Some(id);
    atomic_json(&path.join("repo.json"), repo).map_err(Fault::internal)?;
    Ok(revision)
}

async fn show_head(State(store): State<Store>, Route(name): Route<String>) -> Api<Json<Revision>> {
    let (path, repo) = store.repo(&name)?;
    let id = repo.head.ok_or_else(Fault::missing)?;
    Ok(Json(read_revision(&path, &id)?))
}
fn published_revision(path: &Path, repo: &Repo, id: &str) -> Api<Revision> {
    if !is_hash(id) {
        return Err(Fault::bad("invalid revision ID"));
    }
    let mut current = repo.head.clone();
    while let Some(at) = current {
        let rev = read_revision(path, &at)?;
        if at == id {
            return Ok(rev);
        }
        current = rev.parent;
    }
    Err(Fault::missing())
}
async fn show_rev(
    State(store): State<Store>,
    Route((name, id)): Route<(String, String)>,
) -> Api<Json<Revision>> {
    let (path, repo) = store.repo(&name)?;
    Ok(Json(published_revision(&path, &repo, &id)?))
}
async fn download(
    State(store): State<Store>,
    Route((name, id, digest)): Route<(String, String, String)>,
) -> Api<Bytes> {
    if !is_hash(&digest) {
        return Err(Fault::bad("invalid chunk ID"));
    }
    let (path, repo) = store.repo(&name)?;
    let cached = store
        .readable
        .lock()
        .map_err(Fault::internal)?
        .iter()
        .find(|(repo, revision, _)| repo == &name && revision == &id)
        .map(|(_, _, index)| Arc::clone(index));
    let index = if let Some(index) = cached {
        index
    } else {
        let rev = published_revision(&path, &repo, &id)?;
        let index = Arc::new(rev.manifest.validate().map_err(Fault::internal)?);
        let mut cache = store.readable.lock().map_err(Fault::internal)?;
        if cache.len() >= 8 {
            cache.pop_front();
        }
        cache.push_back((name, id, Arc::clone(&index)));
        index
    };
    if !index.contains_key(&digest) {
        return Err(Fault::missing());
    }
    Ok(Bytes::from(
        fs::read(path.join("chunks").join(digest)).map_err(Fault::internal)?,
    ))
}

pub async fn serve(root: PathBuf, bind: SocketAddr) -> Result<()> {
    if !bind.ip().is_loopback() {
        bail!("prototype only binds to loopback; use an HTTPS reverse proxy to expose it");
    }
    let _guard = root_lock(&root)?;
    let store = Store {
        root,
        lock: Arc::new(Mutex::new(())),
        readable: Arc::new(Mutex::new(VecDeque::new())),
        browser_uploads: Arc::new(tokio::sync::Semaphore::new(4)),
    };
    let api = web::routes(Router::new())
        .route("/health", get(|| async { "ok" }))
        .route("/v1/login", post(login).layer(DefaultBodyLimit::max(2048)))
        .route("/v1/repos/{repo}", put(create))
        .route("/v1/repos/{repo}/missing", post(missing))
        .route("/v1/repos/{repo}/revisions", post(publish))
        .route(
            "/v1/repos/{repo}/chunks/{hash}",
            put(upload).layer(DefaultBodyLimit::max(MAX)),
        )
        .route("/v1/repos/{repo}/head", get(show_head))
        .route("/v1/repos/{repo}/revisions/{revision}", get(show_rev))
        .route(
            "/v1/repos/{repo}/revisions/{revision}/chunks/{hash}",
            get(download),
        )
        .layer(DefaultBodyLimit::max(MANIFEST_MAX))
        .with_state(store);
    let listener = tokio::net::TcpListener::bind(bind).await?;
    println!("MemeSpace listening on http://{}", listener.local_addr()?);
    axum::serve(listener, api).await?;
    Ok(())
}

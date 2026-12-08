use anyhow::{bail, ensure, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

pub const MIN: usize = 64 * 1024;
pub const AVG: usize = 256 * 1024;
pub const MAX: usize = 1024 * 1024;
pub const MANIFEST_MAX: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Human,
    Ai,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    pub hash: String,
    pub len: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
    pub len: u64,
    pub hash: String,
    pub chunks: Vec<Chunk>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: u8,
    pub dirs: Vec<String>,
    pub files: BTreeMap<String, FileEntry>,
}
impl Manifest {
    pub fn validate(&self) -> Result<BTreeMap<String, u32>> {
        ensure!(self.version == 1, "unsupported manifest version");
        ensure!(
            self.files.len() + self.dirs.len() <= 100_000,
            "too many entries"
        );
        let mut names = BTreeSet::new();
        let dirs: BTreeSet<_> = self.dirs.iter().map(String::as_str).collect();
        ensure!(dirs.len() == self.dirs.len(), "duplicate directory");
        let mut chunks = BTreeMap::new();
        for path in self.dirs.iter().chain(self.files.keys()) {
            portable_path(path)?;
            ensure!(
                names.insert(path.to_lowercase()),
                "case-insensitive path collision: {path}"
            );
            if let Some((parent, _)) = path.rsplit_once('/') {
                ensure!(dirs.contains(parent), "missing parent directory: {parent}");
            }
        }
        for f in self.files.values() {
            ensure!(is_hash(&f.hash), "invalid file hash");
            let mut size = 0u64;
            for c in &f.chunks {
                ensure!(
                    is_hash(&c.hash) && c.len > 0 && c.len as usize <= MAX,
                    "invalid chunk"
                );
                size += u64::from(c.len);
                if let Some(previous) = chunks.insert(c.hash.clone(), c.len) {
                    ensure!(previous == c.len, "inconsistent chunk lengths");
                }
            }
            ensure!(size == f.len, "file length does not match its chunks");
            if size == 0 {
                ensure!(f.hash == hash(&[]), "invalid empty file hash");
            }
        }
        Ok(chunks)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub id: String,
    pub parent: Option<String>,
    pub author: String,
    pub created_unix: u64,
    pub manifest: Manifest,
}

pub fn hash(data: &[u8]) -> String {
    blake3::hash(data).to_hex().to_string()
}
pub fn is_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn slug(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        && portable_path(s).is_ok()
}

pub fn portable_path(s: &str) -> Result<()> {
    ensure!((1..=1024).contains(&s.len()), "invalid path length");
    for part in s.split('/') {
        let lower = part.to_ascii_lowercase();
        let stem = lower.split('.').next().unwrap_or("").trim_end();
        let reserved = ["con", "prn", "aux", "nul", "conin$", "conout$"].contains(&stem)
            || ["com", "lpt"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|x| {
                    matches!(
                        x,
                        "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            });
        if part.is_empty()
            || part.len() > 255
            || part.ends_with(['.', ' '])
            || reserved
            || [".git", ".memespace", ".memespace-server"].contains(&lower.as_str())
            || part
                .chars()
                .any(|c| c.is_control() || "<>:\\\"|?*".contains(c))
        {
            bail!("unsupported or unsafe path: {s}");
        }
    }
    Ok(())
}

pub fn random_token() -> Result<String> {
    let mut b = [0; 32];
    getrandom::getrandom(&mut b).map_err(|e| anyhow::anyhow!("could not generate a token: {e}"))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_reader(fs::File::open(path)?)
        .with_context(|| format!("could not read {}", path.display()))
}
pub fn atomic_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("missing parent directory")?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}
pub fn atomic_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    atomic_bytes(path, &serde_json::to_vec(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_nonportable_paths_and_reserved_metadata() {
        for name in [
            "",
            "../outside",
            "/absolute",
            "a//b",
            "C:/host",
            "a\\b",
            "x/.",
            "x/..",
            "x/trailing.",
            "aux.txt",
            "dir/LPT1",
            "f:stream",
            "book/.GiT/config",
            ".MemeSpace/state.json",
            ".memespace-server/minds.json",
        ] {
            assert!(portable_path(name).is_err(), "{name}");
        }
        assert!(portable_path("notes/ایده.md").is_ok());
    }
    #[test]
    fn manifest_rejects_case_collisions_and_invalid_chunk_lengths() {
        let empty = FileEntry {
            len: 0,
            hash: hash(&[]),
            chunks: Vec::new(),
        };
        let mut m = Manifest {
            version: 1,
            dirs: vec!["Folder".into()],
            files: BTreeMap::new(),
        };
        m.files.insert("folder".into(), empty.clone());
        assert!(m.validate().is_err());
        m.files.clear();
        m.files.insert("Folder/file".into(), empty);
        assert!(m.validate().is_ok());
        m.files.get_mut("Folder/file").unwrap().chunks.push(Chunk {
            hash: hash(&[1]),
            len: 1,
        });
        assert!(m.validate().is_err());
    }
}

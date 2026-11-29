//! Incremental library scanner: walks the music folders, re-reads only new or
//! changed files (by mtime + size), reads tags in parallel, and removes
//! tracks whose files are gone.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Instant, UNIX_EPOCH};

use rayon::prelude::*;
use serde::Serialize;
use walkdir::WalkDir;

use super::db::Db;
use super::model::TrackMeta;
use super::tags;

/// Tracks written to the database per transaction.
const BATCH: usize = 500;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub unchanged: usize,
    /// (path, reason) for files that couldn't be read. They are kept out of the library.
    pub errors: Vec<(String, String)>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub done: usize,
    pub total: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub fn scan(
    db: &mut Db,
    roots: &[PathBuf],
    artwork_dir: &Path,
    progress: impl Fn(ScanProgress) + Sync,
) -> Result<ScanReport, ScanError> {
    let started = Instant::now();
    fs::create_dir_all(artwork_dir)?;
    let known = db.known_files()?;
    let mut report = ScanReport::default();

    // 1. Walk every root and decide which files need (re-)reading.
    let mut seen = HashSet::new();
    let mut to_read: Vec<(PathBuf, bool)> = Vec::new(); // (path, is_new)
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file() || !tags::is_audio_file(path) {
                continue;
            }
            let key = path.to_string_lossy().into_owned();
            let stamp = entry.metadata().ok().map(|m| {
                let mtime =
                    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
                (mtime, m.len())
            });
            match (known.get(&key), stamp) {
                (Some(old), Some(new)) if *old == new => report.unchanged += 1,
                (old, _) => to_read.push((path.to_path_buf(), old.is_none())),
            }
            seen.insert(key);
        }
    }

    // 2. Read tags in parallel, writing to the database in batches.
    let total = to_read.len();
    let done = AtomicUsize::new(0);
    progress(ScanProgress { done: 0, total });
    for chunk in to_read.chunks(BATCH) {
        let results: Vec<_> = chunk
            .par_iter()
            .map(|(path, is_new)| {
                let r = read_one(path, artwork_dir);
                let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                if n.is_multiple_of(50) || n == total {
                    progress(ScanProgress { done: n, total });
                }
                (path, *is_new, r)
            })
            .collect();

        let mut metas = Vec::with_capacity(results.len());
        for (path, is_new, r) in results {
            match r {
                Ok(m) => {
                    if is_new {
                        report.added += 1
                    } else {
                        report.updated += 1
                    }
                    metas.push(m);
                }
                Err(e) => report.errors.push((path.to_string_lossy().into_owned(), e)),
            }
        }
        db.upsert_tracks(&metas)?;
    }

    // 3. Remove tracks under these roots whose files no longer exist.
    let gone: Vec<String> = known
        .keys()
        .filter(|p| !seen.contains(*p) && roots.iter().any(|r| Path::new(p).starts_with(r)))
        .cloned()
        .collect();
    report.removed = db.remove_paths(&gone)?;

    report.duration_ms = started.elapsed().as_millis() as u64;
    Ok(report)
}

/// Remove every track that lives under `root` (used when a music folder is removed).
pub fn forget_root(db: &mut Db, root: &Path) -> Result<usize, ScanError> {
    let gone: Vec<String> = db.known_files()?.into_keys().filter(|p| Path::new(p).starts_with(root)).collect();
    Ok(db.remove_paths(&gone)?)
}

fn read_one(path: &Path, artwork_dir: &Path) -> Result<TrackMeta, String> {
    let r = tags::read(path).map_err(|e| e.to_string())?;
    let mut meta = r.meta;
    if let Some(bytes) = r.cover {
        meta.artwork = cache_artwork(&bytes, artwork_dir).ok();
    }
    Ok(meta)
}

/// Store cover art once per unique image; returns the cache file name.
pub fn cache_artwork(bytes: &[u8], dir: &Path) -> std::io::Result<String> {
    let ext = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "webp"
    } else {
        "jpg"
    };
    let name = format!("{}.{ext}", &blake3::hash(bytes).to_hex()[..32]);
    let path = dir.join(&name);
    if !path.exists() {
        // Write to a temp name first so a crash never leaves a half-written image.
        // The temp name is unique per thread: tracks sharing a cover are read in parallel.
        let tmp = dir.join(format!("{name}.{:?}.tmp", std::thread::current().id()).replace(['(', ')', ' '], ""));
        fs::write(&tmp, bytes)?;
        if let Err(e) = fs::rename(&tmp, &path) {
            let _ = fs::remove_file(&tmp);
            // Another thread won the race with identical content: that's fine.
            if !path.exists() {
                return Err(e);
            }
        }
    }
    Ok(name)
}

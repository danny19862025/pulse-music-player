//! Watches music folders and calls back (debounced) when audio files change.
//! Network shares may not deliver change events; manual rescan covers those.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use super::tags;

/// Wait this long after the last change before rescanning (copies come in bursts).
const DEBOUNCE: Duration = Duration::from_secs(3);

pub struct FolderWatcher {
    _watcher: RecommendedWatcher,
}

impl FolderWatcher {
    pub fn start(roots: &[PathBuf], on_change: impl Fn() + Send + 'static) -> notify::Result<Self> {
        let (tx, rx) = mpsc::channel::<()>();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(ev) = res {
                let relevant = ev.paths.iter().any(|p| tags::is_audio_file(p) || p.extension().is_none());
                if relevant && !ev.kind.is_access() {
                    let _ = tx.send(());
                }
            }
        })?;
        for root in roots {
            if let Err(e) = watcher.watch(root, RecursiveMode::Recursive) {
                log::warn!("cannot watch {}: {e}", root.display());
            }
        }
        std::thread::Builder::new()
            .name("folder-watch".into())
            .spawn(move || {
                // Ends when the watcher (and with it the sender) is dropped.
                while rx.recv().is_ok() {
                    while rx.recv_timeout(DEBOUNCE).is_ok() {}
                    on_change();
                }
            })
            .expect("spawn watcher thread");
        Ok(Self { _watcher: watcher })
    }
}

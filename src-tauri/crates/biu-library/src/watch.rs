//! Debounced filesystem watching that keeps the library in sync.
//!
//! The watcher owns a [`notify`] backend and a worker thread. Events are
//! coalesced for [`WatchOptions::debounce`] before the worker applies them to
//! the database, so copying a directory into a watched root triggers a single
//! incremental update instead of one per file.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::{Database, LibraryError, WatchReport};

/// Called after a batch of changes was applied.
pub type WatchCallback = Arc<dyn Fn(&WatchReport) + Send + Sync + 'static>;

#[derive(Debug, Clone)]
pub struct WatchOptions {
    /// Directory names or absolute prefixes skipped by the library scan.
    pub excludes: Vec<String>,
    /// How long to wait for more events before applying a batch.
    pub debounce: Duration,
}

impl Default for WatchOptions {
    fn default() -> Self {
        Self {
            excludes: Vec::new(),
            debounce: Duration::from_millis(400),
        }
    }
}

/// A running recursive watcher.
///
/// Dropping the watcher stops the backend, signals the worker, and waits for
/// it to finish applying the current batch.
pub struct LibraryWatcher {
    _watcher: RecommendedWatcher,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl LibraryWatcher {
    /// Starts watching `roots`, applying changes to the database at
    /// `database_file`.
    pub fn start(
        database_file: PathBuf,
        cover_dir: Option<PathBuf>,
        roots: Vec<PathBuf>,
        options: WatchOptions,
        on_change: Option<WatchCallback>,
    ) -> Result<Self, LibraryError> {
        let (sender, receiver) = mpsc::channel::<PathBuf>();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let Ok(event) = event else { return };
                if matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                ) {
                    send_paths(&sender, event.paths);
                }
            })
            .map_err(notify_error)?;

        let mut watched = Vec::new();
        for root in &roots {
            if !root.is_dir() {
                continue;
            }
            watcher
                .watch(root, RecursiveMode::Recursive)
                .map_err(notify_error)?;
            watched.push(root.clone());
        }

        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = stop.clone();
        let worker = std::thread::Builder::new()
            .name("biu-library-watch".into())
            .spawn(move || {
                run_worker(
                    receiver,
                    stop_flag,
                    database_file,
                    cover_dir,
                    watched,
                    options,
                    on_change,
                );
            })
            .map_err(|err| LibraryError::Io(std::io::Error::other(err)))?;

        Ok(Self {
            _watcher: watcher,
            stop,
            worker: Some(worker),
        })
    }
}

impl Drop for LibraryWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn send_paths(sender: &Sender<PathBuf>, paths: Vec<PathBuf>) {
    for path in paths {
        if sender.send(path).is_err() {
            break;
        }
    }
}

fn notify_error(err: notify::Error) -> LibraryError {
    LibraryError::Io(std::io::Error::other(err))
}

fn run_worker(
    receiver: Receiver<PathBuf>,
    stop: Arc<AtomicBool>,
    database_file: PathBuf,
    cover_dir: Option<PathBuf>,
    roots: Vec<PathBuf>,
    options: WatchOptions,
    on_change: Option<WatchCallback>,
) {
    let mut database: Option<Database> = None;
    while !stop.load(Ordering::Relaxed) {
        let first = match receiver.recv_timeout(Duration::from_millis(250)) {
            Ok(path) => path,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        let mut batch: BTreeSet<PathBuf> = BTreeSet::new();
        batch.insert(first);
        let deadline = Instant::now() + options.debounce;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match receiver.recv_timeout(remaining) {
                Ok(path) => {
                    batch.insert(path);
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }

        if stop.load(Ordering::Relaxed) {
            break;
        }

        if database.is_none() {
            match Database::open(&database_file) {
                Ok(mut opened) => {
                    if let Some(dir) = cover_dir.as_deref() {
                        opened.set_cover_dir(dir);
                    }
                    database = Some(opened);
                }
                Err(err) => {
                    eprintln!(
                        "biu-library: cannot open {} for watching: {err}",
                        database_file.display()
                    );
                    continue;
                }
            }
        }

        let Some(db) = database.as_mut() else {
            continue;
        };
        let report = apply_batch(db, &roots, &options.excludes, &batch);
        if !report.is_empty() {
            if let Some(callback) = on_change.as_ref() {
                callback(&report);
            }
        }
    }
}

fn apply_batch(
    db: &mut Database,
    roots: &[PathBuf],
    excludes: &[String],
    events: &BTreeSet<PathBuf>,
) -> WatchReport {
    let mut report = WatchReport::default();
    let Ok(folders) = db.list_folders() else {
        report.skipped = events.len() as u64;
        return report;
    };

    let mut buckets: Vec<(i64, PathBuf, Vec<PathBuf>)> = Vec::new();
    for (folder_id, path, _) in folders {
        let root = PathBuf::from(path);
        if roots.iter().any(|watched| is_under(&root, watched)) {
            buckets.push((folder_id, root, Vec::new()));
        }
    }

    for event in events {
        let best = buckets
            .iter()
            .enumerate()
            .filter(|(_, (_, root, _))| is_under(event, root))
            .max_by_key(|(_, (_, root, _))| root.components().count())
            .map(|(index, _)| index);
        match best {
            Some(index) => buckets[index].2.push(event.clone()),
            None => report.skipped += 1,
        }
    }

    for (folder_id, root, paths) in buckets {
        if paths.is_empty() {
            continue;
        }
        match db.apply_watch_changes(folder_id, &root, excludes, &paths) {
            Ok(chunk) => {
                report.added += chunk.added;
                report.updated += chunk.updated;
                report.removed += chunk.removed;
                report.skipped += chunk.skipped;
            }
            Err(_) => report.skipped += paths.len() as u64,
        }
    }
    report
}

fn is_under(path: &Path, root: &Path) -> bool {
    if path == root || path.starts_with(root) {
        return true;
    }
    #[cfg(windows)]
    {
        let path = path.to_string_lossy().to_ascii_lowercase();
        let mut root = root.to_string_lossy().to_ascii_lowercase();
        if path == root {
            return true;
        }
        if !root.ends_with('\\') {
            root.push('\\');
        }
        path.starts_with(&root)
    }
    #[cfg(not(windows))]
    false
}

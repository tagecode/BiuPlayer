use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use base64::Engine;
use biu_ipc::{
    AlbumArtistDto, AlbumDto, ArtistDto, CommandError, FolderDto, GenreDto, LibraryScanDto,
    LibraryScanStatusDto, LibraryTrackDto, PlaylistDto, PlaylistItemDto, YearDto,
};
use biu_library::watch::{LibraryWatcher, WatchOptions};
use biu_library::{Database, ScanControl, ScanOutcome, ScanProgress, ScanReport, TrackListItem};
use tauri::{Emitter, Manager, State};

use crate::commands::settings::SettingsState;

#[derive(Default)]
pub struct ScanSession {
    pub status: LibraryScanStatusDto,
    control: Option<Arc<ScanControl>>,
    progress: Option<Arc<ScanProgress>>,
}

pub struct LibraryState {
    pub db: Arc<Mutex<Option<Database>>>,
    pub database_file: PathBuf,
    pub scan: Arc<Mutex<ScanSession>>,
    pub watch: Arc<Mutex<Option<LibraryWatcher>>>,
    app: Arc<Mutex<Option<tauri::AppHandle>>>,
}

impl LibraryState {
    pub fn new(db: Option<Database>, database_file: PathBuf) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            database_file,
            scan: Arc::new(Mutex::new(ScanSession::default())),
            watch: Arc::new(Mutex::new(None)),
            app: Arc::new(Mutex::new(None)),
        }
    }

    /// Remembers the app handle used to emit change events. Called once from
    /// `setup`; until then watches are not started (and tests stay headless).
    pub fn attach_app(&self, app: tauri::AppHandle) {
        *self
            .app
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(app);
    }

    /// Rebuilds the filesystem watcher for the folders currently in the
    /// library. The previous watcher is stopped before the new one starts so
    /// removed folders are not watched anymore.
    pub fn restart_watch(&self) {
        let app = self
            .app
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let Some(app) = app else {
            return;
        };
        restart_watch(&self.db, &self.database_file, &self.watch, &app);
    }
}

fn restart_watch(
    db: &Arc<Mutex<Option<Database>>>,
    database_file: &Path,
    watch: &Mutex<Option<LibraryWatcher>>,
    app: &tauri::AppHandle,
) {
    let (enabled, excludes) = app
        .try_state::<SettingsState>()
        .and_then(|state| {
            state.settings.lock().ok().map(|settings| {
                (
                    settings.library.watch,
                    settings.library.exclude_globs.clone(),
                )
            })
        })
        .unwrap_or((true, Vec::new()));

    let mut slot = watch
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = None;
    if !enabled {
        return;
    }

    let roots = {
        let guard = db.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(database) = guard.as_ref() else {
            return;
        };
        match database.list_folders() {
            Ok(folders) => folders
                .into_iter()
                .map(|(_, path, _)| PathBuf::from(path))
                .filter(|root| root.is_dir())
                .collect::<Vec<_>>(),
            Err(err) => {
                tracing::warn!(error = %err, "cannot list folders for watching");
                return;
            }
        }
    };
    if roots.is_empty() {
        return;
    }

    let handle = app.clone();
    let callback: biu_library::WatchCallback = Arc::new(move |report| {
        let payload = serde_json::json!({
            "added": report.added,
            "updated": report.updated,
            "removed": report.removed,
        });
        if let Err(err) = handle.emit("library:changed", payload) {
            tracing::warn!(error = %err, "cannot emit library change event");
        }
    });

    let cover_dir = database_file.parent().map(|parent| parent.join("covers"));
    match LibraryWatcher::start(
        database_file.to_path_buf(),
        cover_dir,
        roots,
        WatchOptions {
            excludes,
            ..WatchOptions::default()
        },
        Some(callback),
    ) {
        Ok(watcher) => *slot = Some(watcher),
        Err(err) => tracing::warn!(error = %err, "cannot start library watcher"),
    }
}

fn lock_db(state: &LibraryState) -> std::sync::MutexGuard<'_, Option<Database>> {
    state
        .db
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_scan(state: &LibraryState) -> std::sync::MutexGuard<'_, ScanSession> {
    state
        .scan
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn scan_dto(report: ScanReport, total: f64) -> LibraryScanDto {
    LibraryScanDto {
        files_seen: report.files_seen as f64,
        inserted: report.inserted as f64,
        updated: report.updated as f64,
        skipped: report.skipped as f64,
        elapsed_ms: report.elapsed_ms as f64,
        total_tracks: total,
    }
}

fn canonical_folder(path: &str) -> Result<PathBuf, CommandError> {
    let root = Path::new(path);
    if !root.is_dir() {
        return Err(CommandError::invalid_argument(
            "folder does not exist or is not a directory",
        ));
    }
    root.canonicalize()
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn library_add_folder(
    path: String,
    state: State<'_, LibraryState>,
) -> Result<LibraryScanDto, CommandError> {
    let root = canonical_folder(&path)?;

    let mut guard = lock_db(&state);
    let outcome = (|| -> Result<LibraryScanDto, CommandError> {
        let database = guard
            .as_mut()
            .ok_or_else(|| CommandError::internal("library database is not open"))?;
        let folder_id = database
            .add_folder(&root)
            .map_err(|err| CommandError::internal(err.to_string()))?;
        let report = database
            .scan_folder(folder_id, &root)
            .map_err(|err| CommandError::internal(err.to_string()))?;
        let total = database
            .track_count()
            .map_err(|err| CommandError::internal(err.to_string()))?;
        Ok(scan_dto(report, total as f64))
    })();
    drop(guard);
    state.restart_watch();
    outcome
}

#[tauri::command]
#[specta::specta]
pub fn library_import_files(
    paths: Vec<String>,
    state: State<'_, LibraryState>,
) -> Result<f64, CommandError> {
    if paths.len() > 1000 {
        return Err(CommandError::invalid_argument(
            "at most 1000 files can be imported at once",
        ));
    }
    let mut guard = lock_db(&state);
    let outcome = (|| -> Result<f64, CommandError> {
        let database = guard
            .as_mut()
            .ok_or_else(|| CommandError::internal("library database is not open"))?;
        let mut imported = 0.0f64;
        for raw in paths {
            let path = Path::new(&raw);
            if !path.is_file() {
                tracing::warn!(path = %raw, "skipped import: not a file");
                continue;
            }
            match database.import_file(path) {
                Ok(_) => imported += 1.0,
                Err(err) => tracing::warn!(path = %raw, error = %err, "failed to import file"),
            }
        }
        Ok(imported)
    })();
    drop(guard);
    state.restart_watch();
    outcome
}

fn begin_scan(
    state: &LibraryState,
    roots: Vec<PathBuf>,
    excludes: Vec<String>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let mut session = lock_scan(state);
    if session.status.state == "scanning" || session.status.state == "cancelling" {
        return Err(CommandError::invalid_argument("a scan is already running"));
    }
    if session.control.is_some() {
        return Err(CommandError::invalid_argument(
            "the previous scan is still stopping",
        ));
    }
    let first = roots
        .first()
        .ok_or_else(|| CommandError::invalid_argument("no folder to scan"))?;

    let control = Arc::new(ScanControl::default());
    let progress = Arc::new(ScanProgress::default());
    let status = LibraryScanStatusDto {
        state: "scanning".to_string(),
        root: Some(first.display().to_string()),
        files_seen: 0.0,
        inserted: 0.0,
        skipped: 0.0,
        total_tracks: session.status.total_tracks,
        error: None,
    };
    session.status = status.clone();
    session.control = Some(control.clone());
    session.progress = Some(progress.clone());
    drop(session);

    let database_file = state.database_file.clone();
    let session = state.scan.clone();
    let db_slot = state.db.clone();
    let watch_slot = state.watch.clone();
    let watch_file = state.database_file.clone();
    let app_slot = state.app.clone();
    std::thread::spawn(move || {
        let mut files_seen = 0u64;
        let mut inserted = 0u64;
        let mut skipped = 0u64;
        let mut failure: Option<String> = None;
        let mut outcome = "completed";

        let opened = Database::open(&database_file).map(|mut database| {
            if let Some(parent) = database_file.parent() {
                database.set_cover_dir(parent.join("covers"));
            }
            database
        });
        match opened {
            Ok(mut database) => {
                for root in roots {
                    {
                        let mut session = session
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        session.status.root = Some(root.display().to_string());
                    }
                    let result = database.add_folder(&root).and_then(|folder_id| {
                        database.scan_folder_controlled_filtered(
                            folder_id, &root, &control, &progress, &excludes,
                        )
                    });
                    match result {
                        Ok(ScanOutcome::Completed(report)) => {
                            files_seen += report.files_seen;
                            inserted += report.inserted;
                            skipped += report.skipped;
                        }
                        Ok(ScanOutcome::Paused(report)) => {
                            files_seen += report.files_seen;
                            inserted += report.inserted;
                            skipped += report.skipped;
                            outcome = "paused";
                            break;
                        }
                        Ok(ScanOutcome::Cancelled(report)) => {
                            files_seen += report.files_seen;
                            inserted += report.inserted;
                            skipped += report.skipped;
                            outcome = "cancelled";
                            break;
                        }
                        Err(err) => {
                            failure = Some(err.to_string());
                            outcome = "error";
                            break;
                        }
                    }
                }
            }
            Err(err) => {
                failure = Some(err.to_string());
                outcome = "error";
            }
        }

        let mut session = session
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        session.status.state = outcome.to_string();
        session.status.files_seen = files_seen as f64;
        session.status.inserted = inserted as f64;
        session.status.skipped = skipped as f64;
        session.status.total_tracks += inserted as f64;
        session.status.error = failure;
        session.control = None;
        session.progress = None;
        drop(session);

        // The scan connection is closed by now; pick up folders added by the
        // scan so the watcher covers them too.
        let app = app_slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        if let Some(app) = app {
            restart_watch(&db_slot, &watch_file, &watch_slot, &app);
        }
    });

    Ok(status)
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_start(
    path: String,
    state: State<'_, LibraryState>,
    settings: State<'_, SettingsState>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let root = canonical_folder(&path)?;
    let excludes = settings
        .settings
        .lock()
        .map(|settings| settings.library.exclude_globs.clone())
        .unwrap_or_default();
    begin_scan(&state, vec![root], excludes)
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_start_many(
    paths: Vec<String>,
    state: State<'_, LibraryState>,
    settings: State<'_, SettingsState>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for path in paths.iter().take(64) {
        let root = canonical_folder(path)?;
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let excludes = settings
        .settings
        .lock()
        .map(|settings| settings.library.exclude_globs.clone())
        .unwrap_or_default();
    begin_scan(&state, roots, excludes)
}

#[tauri::command]
#[specta::specta]
pub fn library_remove_folder(id: f64, state: State<'_, LibraryState>) -> Result<(), CommandError> {
    let outcome = (|| -> Result<(), CommandError> {
        let guard = lock_db(&state);
        let Some(database) = guard.as_ref() else {
            return Err(CommandError::internal("library database is not open"));
        };
        if !database
            .remove_folder(id as i64)
            .map_err(|err| CommandError::internal(err.to_string()))?
        {
            return Err(CommandError::invalid_argument("folder not found"));
        }
        Ok(())
    })();
    if outcome.is_ok() {
        state.restart_watch();
    }
    outcome
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_status(state: State<'_, LibraryState>) -> LibraryScanStatusDto {
    let mut session = lock_scan(&state);
    if session.status.state == "scanning" {
        if let Some(progress) = session.progress.as_ref() {
            let (seen, inserted, skipped) = progress.snapshot();
            session.status.files_seen = seen as f64;
            session.status.inserted = inserted as f64;
            session.status.skipped = skipped as f64;
        }
    }
    session.status.clone()
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_pause(
    state: State<'_, LibraryState>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let mut session = lock_scan(&state);
    if session.status.state != "scanning" {
        return Err(CommandError::invalid_argument("no scan is running"));
    }
    if let Some(control) = session.control.as_ref() {
        control.pause();
    }
    session.status.state = "paused".to_string();
    Ok(session.status.clone())
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_resume(
    state: State<'_, LibraryState>,
    settings: State<'_, SettingsState>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let root = {
        let session = lock_scan(&state);
        if session.status.state != "paused" && session.status.state != "cancelled" {
            return Err(CommandError::invalid_argument("no paused scan to resume"));
        }
        session
            .status
            .root
            .clone()
            .ok_or_else(|| CommandError::internal("scan root is missing"))?
    };
    let excludes = settings
        .settings
        .lock()
        .map(|settings| settings.library.exclude_globs.clone())
        .unwrap_or_default();
    begin_scan(&state, vec![PathBuf::from(root)], excludes)
}

#[tauri::command]
#[specta::specta]
pub fn library_scan_cancel(
    state: State<'_, LibraryState>,
) -> Result<LibraryScanStatusDto, CommandError> {
    let mut session = lock_scan(&state);
    if session.status.state != "scanning" && session.status.state != "paused" {
        return Err(CommandError::invalid_argument("no scan to cancel"));
    }
    if let Some(control) = session.control.as_ref() {
        control.cancel();
    }
    session.status.state = "cancelled".to_string();
    Ok(session.status.clone())
}

fn track_dto(track: TrackListItem) -> LibraryTrackDto {
    LibraryTrackDto {
        id: track.id as f64,
        title: track.title,
        artist: track.artist,
        album: track.album,
        duration_ms: track.duration_ms.map(|value| value as f64),
        format: track.format,
        path: track.path,
        added_at: track.added_at,
    }
}

#[tauri::command]
#[specta::specta]
pub fn library_tracks(
    limit: u32,
    offset: u32,
    sort: Option<String>,
    descending: Option<bool>,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let tracks = database
        .list_tracks_sorted(
            limit.min(1000) as usize,
            offset as usize,
            sort.as_deref().unwrap_or("title"),
            descending.unwrap_or(false),
        )
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(tracks.into_iter().map(track_dto).collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_track_count(state: State<'_, LibraryState>) -> f64 {
    let guard = lock_db(&state);
    guard
        .as_ref()
        .and_then(|database| database.track_count().ok())
        .unwrap_or(0) as f64
}

#[tauri::command]
#[specta::specta]
pub fn library_move_track(
    track_id: f64,
    before_id: Option<f64>,
    after_id: Option<f64>,
    state: tauri::State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let mut guard = state.db.lock().unwrap();
    let Some(db) = guard.as_mut() else {
        return Err(CommandError::internal("library not initialized"));
    };
    db.move_track(
        track_id as i64,
        before_id.map(|value| value as i64),
        after_id.map(|value| value as i64),
    )
    .map_err(|err| CommandError::internal(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn library_search(
    query: String,
    limit: u32,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let tracks = database
        .search(query, limit.min(200) as usize)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(tracks.into_iter().map(track_dto).collect())
}

#[tauri::command]
#[specta::specta]
pub fn playlist_list(state: State<'_, LibraryState>) -> Result<Vec<PlaylistDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_playlists()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| PlaylistDto {
            id: row.id as f64,
            name: row.name,
            track_count: row.track_count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn playlist_create(name: String, state: State<'_, LibraryState>) -> Result<f64, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .create_playlist(&name)
        .map(|id| id as f64)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_rename(
    id: f64,
    name: String,
    state: State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .rename_playlist(id as i64, &name)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_delete(id: f64, state: State<'_, LibraryState>) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .delete_playlist(id as i64)
        .map_err(|err| CommandError::internal(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_reorder_all(
    ids: Vec<f64>,
    state: State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    let ids: Vec<i64> = ids.into_iter().map(|id| id as i64).collect();
    database
        .reorder_playlists(&ids)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_items(
    id: f64,
    state: State<'_, LibraryState>,
) -> Result<Vec<PlaylistItemDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .playlist_items(id as i64)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| PlaylistItemDto {
            position: row.position as f64,
            track: track_dto(row.track),
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn playlist_add_tracks(
    id: f64,
    track_ids: Vec<f64>,
    state: State<'_, LibraryState>,
) -> Result<f64, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    let ids: Vec<i64> = track_ids.iter().map(|value| *value as i64).collect();
    database
        .add_tracks_to_playlist(id as i64, &ids)
        .map(|count| count as f64)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_copy(
    id: f64,
    name: String,
    state: State<'_, LibraryState>,
) -> Result<f64, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .copy_playlist(id as i64, &name)
        .map(|value| value as f64)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_remove_items(
    id: f64,
    positions: Vec<f64>,
    state: State<'_, LibraryState>,
) -> Result<f64, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    let values: Vec<i64> = positions.iter().map(|value| *value as i64).collect();
    database
        .remove_playlist_items(id as i64, &values)
        .map(|count| count as f64)
        .map_err(|err| CommandError::internal(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_reorder(
    id: f64,
    track_ids: Vec<f64>,
    state: State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    let values: Vec<i64> = track_ids.iter().map(|value| *value as i64).collect();
    database
        .reorder_playlist_items(id as i64, &values)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_add_paths(
    id: f64,
    paths: Vec<String>,
    state: State<'_, LibraryState>,
) -> Result<f64, CommandError> {
    let mut guard = lock_db(&state);
    let Some(database) = guard.as_mut() else {
        return Err(CommandError::internal("library database is not open"));
    };
    let playlist_id = id as i64;
    let mut roots: Vec<PathBuf> = Vec::new();
    for raw in &paths {
        let path = PathBuf::from(raw);
        if !path.exists() {
            continue;
        }
        let root = if path.is_dir() {
            path
        } else {
            match path.parent() {
                Some(parent) => parent.to_path_buf(),
                None => continue,
            }
        };
        let root = root.canonicalize().unwrap_or(root);
        if !roots.iter().any(|entry| entry == &root) {
            roots.push(root);
        }
    }
    for root in &roots {
        let folder = database
            .add_folder(root)
            .map_err(|err| CommandError::invalid_argument(err.to_string()))?;
        database
            .scan_folder(folder, root)
            .map_err(|err| CommandError::internal(err.to_string()))?;
    }
    let mut track_ids: Vec<i64> = Vec::new();
    for raw in &paths {
        let path = PathBuf::from(raw);
        let path = path.canonicalize().unwrap_or(path);
        let value = path.to_string_lossy().to_string();
        if path.is_dir() {
            track_ids.extend(
                database
                    .track_ids_under(&value)
                    .map_err(|err| CommandError::internal(err.to_string()))?,
            );
        } else if let Some(track_id) = database
            .track_id_by_path(&value)
            .map_err(|err| CommandError::internal(err.to_string()))?
        {
            track_ids.push(track_id);
        }
    }
    track_ids.sort_unstable();
    track_ids.dedup();
    database
        .add_tracks_to_playlist(playlist_id, &track_ids)
        .map(|count| count as f64)
        .map_err(|err| CommandError::invalid_argument(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_remove_item(
    id: f64,
    position: f64,
    state: State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .remove_playlist_item(id as i64, position as i64)
        .map_err(|err| CommandError::internal(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn playlist_move_item(
    id: f64,
    from: f64,
    to: f64,
    state: State<'_, LibraryState>,
) -> Result<(), CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Err(CommandError::internal("library database is not open"));
    };
    database
        .move_playlist_item(id as i64, from as i64, to as i64)
        .map_err(|err| CommandError::internal(err.to_string()))
}

#[tauri::command]
#[specta::specta]
pub fn library_albums(state: State<'_, LibraryState>) -> Result<Vec<AlbumDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_albums()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| AlbumDto {
            id: row.id as f64,
            title: row.title,
            artist: row.artist,
            year: row.year.map(|value| value as f64),
            track_count: row.track_count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_album_tracks(
    id: f64,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .album_tracks(id as i64)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows.into_iter().map(track_dto).collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_artists(state: State<'_, LibraryState>) -> Result<Vec<ArtistDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_artists()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| ArtistDto {
            id: row.id as f64,
            name: row.name,
            track_count: row.track_count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_album_artists(
    state: State<'_, LibraryState>,
) -> Result<Vec<AlbumArtistDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_album_artists()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|row| AlbumArtistDto {
            name: row.name,
            track_count: row.track_count as f64,
            album_count: row.album_count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_album_artist_tracks(
    name: String,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .album_artist_tracks(&name)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows.into_iter().map(track_dto).collect())
}
#[tauri::command]
#[specta::specta]
pub fn library_artist_tracks(
    id: f64,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .artist_tracks(id as i64)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows.into_iter().map(track_dto).collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_genres(state: State<'_, LibraryState>) -> Result<Vec<GenreDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_genres()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(name, count)| GenreDto {
            name,
            track_count: count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_genre_tracks(
    name: String,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    browse_tracks(&state, "genre", &name)
}

#[tauri::command]
#[specta::specta]
pub fn library_years(state: State<'_, LibraryState>) -> Result<Vec<YearDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_years()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(year, count)| YearDto {
            year: year as f64,
            track_count: count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_year_tracks(
    year: f64,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    browse_tracks(&state, "year", &(year as i64).to_string())
}

#[tauri::command]
#[specta::specta]
pub fn library_folders(state: State<'_, LibraryState>) -> Result<Vec<FolderDto>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .list_folders()
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, path, count)| FolderDto {
            id: id as f64,
            path,
            track_count: count as f64,
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_folder_tracks(
    id: f64,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    browse_tracks(&state, "folder", &(id as i64).to_string())
}

fn browse_tracks(
    state: &State<'_, LibraryState>,
    filter: &str,
    value: &str,
) -> Result<Vec<LibraryTrackDto>, CommandError> {
    let guard = lock_db(state);
    let Some(database) = guard.as_ref() else {
        return Ok(Vec::new());
    };
    let rows = database
        .browse_tracks(filter, value)
        .map_err(|err| CommandError::internal(err.to_string()))?;
    Ok(rows.into_iter().map(track_dto).collect())
}

#[tauri::command]
#[specta::specta]
pub fn library_album_cover(
    id: f64,
    state: State<'_, LibraryState>,
) -> Result<Option<String>, CommandError> {
    let guard = lock_db(&state);
    let Some(database) = guard.as_ref() else {
        return Ok(None);
    };
    let Some(path) = database
        .album_cover_path(id as i64)
        .map_err(|err| CommandError::internal(err.to_string()))?
    else {
        return Ok(None);
    };
    let bytes = std::fs::read(&path).map_err(|err| CommandError::internal(err.to_string()))?;
    let mime = match Path::new(&path)
        .extension()
        .and_then(|value| value.to_str())
    {
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        Some("tiff") => "image/tiff",
        _ => "image/jpeg",
    };
    Ok(Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )))
}

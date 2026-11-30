use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use biu_library::{Database, LibraryWatcher, WatchOptions, WatchReport};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "biu-watch-test-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        unique
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write_file(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, []).unwrap();
}

#[test]
fn apply_watch_changes_adds_updates_and_removes() {
    let root = temp_root().canonicalize().unwrap();
    let mut db = Database::open(root.join("test.db")).unwrap();
    let folder_id = db.add_folder(&root).unwrap();

    let track = root.join("song.mp3");
    write_file(&track);

    let report = db
        .apply_watch_changes(folder_id, &root, &[], std::slice::from_ref(&track))
        .unwrap();
    assert_eq!(
        report,
        WatchReport {
            added: 1,
            updated: 0,
            removed: 0,
            skipped: 0
        }
    );
    assert_eq!(db.track_count().unwrap(), 1);

    let report = db
        .apply_watch_changes(folder_id, &root, &[], std::slice::from_ref(&track))
        .unwrap();
    assert_eq!(
        report,
        WatchReport {
            added: 0,
            updated: 1,
            removed: 0,
            skipped: 0
        }
    );
    assert_eq!(db.track_count().unwrap(), 1);

    let ghost = root.join("ghost.mp3");
    let report = db
        .apply_watch_changes(folder_id, &root, &[], &[ghost])
        .unwrap();
    assert_eq!(report.removed, 0);
    assert_eq!(db.track_count().unwrap(), 1);

    std::fs::remove_file(&track).unwrap();
    let report = db
        .apply_watch_changes(folder_id, &root, &[], &[track])
        .unwrap();
    assert_eq!(
        report,
        WatchReport {
            added: 0,
            updated: 0,
            removed: 1,
            skipped: 0
        }
    );
    assert_eq!(db.track_count().unwrap(), 0);

    drop(db);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn apply_watch_changes_skips_hidden_and_excluded_paths() {
    let root = temp_root().canonicalize().unwrap();
    let mut db = Database::open(root.join("test.db")).unwrap();
    let folder_id = db.add_folder(&root).unwrap();

    let dotfile = root.join(".hidden.mp3");
    write_file(&dotfile);
    assert_eq!(
        db.apply_watch_changes(folder_id, &root, &[], &[dotfile])
            .unwrap(),
        WatchReport {
            added: 0,
            updated: 0,
            removed: 0,
            skipped: 1
        }
    );

    let excluded = root.join("skip").join("song.mp3");
    write_file(&excluded);
    assert_eq!(
        db.apply_watch_changes(folder_id, &root, &["skip".to_string()], &[excluded])
            .unwrap(),
        WatchReport {
            added: 0,
            updated: 0,
            removed: 0,
            skipped: 1
        }
    );
    assert_eq!(db.track_count().unwrap(), 0);

    drop(db);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn apply_watch_changes_walks_new_directories() {
    let root = temp_root().canonicalize().unwrap();
    let mut db = Database::open(root.join("test.db")).unwrap();
    let folder_id = db.add_folder(&root).unwrap();

    let album = root.join("album");
    write_file(&album.join("one.mp3"));
    write_file(&album.join("two.flac"));
    write_file(&album.join("cover.jpg"));

    let report = db
        .apply_watch_changes(folder_id, &root, &[], std::slice::from_ref(&album))
        .unwrap();
    assert_eq!(report.added, 2);
    assert_eq!(db.track_count().unwrap(), 2);

    std::fs::remove_dir_all(&album).unwrap();
    let report = db
        .apply_watch_changes(folder_id, &root, &[], &[album])
        .unwrap();
    assert_eq!(report.removed, 2);
    assert_eq!(db.track_count().unwrap(), 0);

    drop(db);
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(windows)]
#[test]
fn scan_skips_windows_hidden_files_and_directories() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        SetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN,
    };

    fn set_hidden(path: &Path, directory: bool) {
        let mut attributes = FILE_ATTRIBUTE_HIDDEN;
        if directory {
            attributes |= FILE_ATTRIBUTE_DIRECTORY;
        }
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let result = unsafe { SetFileAttributesW(wide.as_ptr(), attributes) };
        assert_ne!(
            result,
            0,
            "SetFileAttributesW failed for {}",
            path.display()
        );
    }

    let root = temp_root().canonicalize().unwrap();
    let visible = root.join("visible.mp3");
    write_file(&visible);
    let hidden_file = root.join("hidden.mp3");
    write_file(&hidden_file);
    set_hidden(&hidden_file, false);

    let hidden_dir = root.join("hidden-dir");
    write_file(&hidden_dir.join("inside.mp3"));
    set_hidden(&hidden_dir, true);

    let mut db = Database::open(root.join("test.db")).unwrap();
    let folder_id = db.add_folder(&root).unwrap();
    db.scan_folder(folder_id, &root).unwrap();

    assert_eq!(db.track_count().unwrap(), 1);
    let tracks = db.list_tracks(10, 0).unwrap();
    assert!(tracks[0].path.ends_with("visible.mp3"));

    let report = db
        .apply_watch_changes(folder_id, &root, &[], &[hidden_file, hidden_dir])
        .unwrap();
    assert_eq!(
        report,
        WatchReport {
            added: 0,
            updated: 0,
            removed: 0,
            skipped: 2
        }
    );
    assert_eq!(db.track_count().unwrap(), 1);

    let inside_hidden_dir = root.join("hidden-dir").join("inside.mp3");
    let report = db
        .apply_watch_changes(
            folder_id,
            &root,
            &[],
            std::slice::from_ref(&inside_hidden_dir),
        )
        .unwrap();
    assert_eq!(report.skipped, 1);
    assert_eq!(db.track_count().unwrap(), 1);

    drop(db);
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(windows)]
#[test]
fn apply_watch_changes_matches_canonicalized_track_paths() {
    // `import_file_into` stores the canonicalized path (with the Windows `\\?\`
    // prefix), while watcher events name the plain path. Deleting the file must
    // still find the stored row.
    let root = temp_root();
    let mut db = Database::open(root.join("test.db")).unwrap();
    let folder_id = db.add_folder(&root).unwrap();

    let track = root.join("plain-path.mp3");
    write_file(&track);
    let report = db
        .apply_watch_changes(folder_id, &root, &[], std::slice::from_ref(&track))
        .unwrap();
    assert_eq!(report.added, 1);
    let tracks = db.list_tracks(10, 0).unwrap();
    assert_ne!(
        tracks[0].path,
        track.display().to_string(),
        "stored path should be canonicalized"
    );

    std::fs::remove_file(&track).unwrap();
    let report = db
        .apply_watch_changes(folder_id, &root, &[], &[track])
        .unwrap();
    assert_eq!(report.removed, 1);
    assert_eq!(db.track_count().unwrap(), 0);

    drop(db);
    std::fs::remove_dir_all(&root).unwrap();
}

fn wait_for_track_count(database_file: &Path, expected: u64) -> bool {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if let Ok(db) = Database::open(database_file) {
            if let Ok(count) = db.track_count() {
                if count == expected {
                    return true;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

#[test]
fn watcher_indexes_created_and_deleted_files() {
    let root = temp_root().canonicalize().unwrap();
    let database_file = root.join("index.db");
    {
        let db = Database::open(&database_file).unwrap();
        db.add_folder(&root).unwrap();
    }

    let watcher = LibraryWatcher::start(
        database_file.clone(),
        None,
        vec![root.clone()],
        WatchOptions {
            excludes: Vec::new(),
            debounce: Duration::from_millis(250),
        },
        None,
    )
    .expect("start watcher");

    let track = root.join("watched.mp3");
    write_file(&track);
    assert!(
        wait_for_track_count(&database_file, 1),
        "watcher did not index a created file"
    );

    std::fs::remove_file(&track).unwrap();
    assert!(
        wait_for_track_count(&database_file, 0),
        "watcher did not remove a deleted file"
    );

    drop(watcher);
    std::fs::remove_dir_all(&root).unwrap();
}

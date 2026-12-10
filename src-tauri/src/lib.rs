pub mod commands;
mod diagnostics;
mod logging;
pub mod queue;
mod tray;

use std::path::Path;
#[cfg(debug_assertions)]
use std::path::PathBuf;

use biu_core::AppPaths;
use biu_ipc::{
    AppInfo, AppPathsInfo, AudioDevice, LibraryScanDto, LibraryScanStatusDto, LibraryTrackDto,
    PingReply, PlayerStateDto, TestTick,
};
#[cfg(debug_assertions)]
use specta_typescript::Typescript;
use tauri::{Emitter, Listener, Manager};
use tauri_specta::{collect_commands, Builder};

#[cfg(debug_assertions)]
fn bindings_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts")
}

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::system::app_info,
            commands::system::app_ping,
            commands::system::emit_test_events,
            commands::system::audio_devices,
            commands::system::app_paths,
            commands::system::crash_report,
            commands::system::export_diagnostics,
            commands::system::startup_args,
            commands::system::portable_flag_set,
            commands::windowing::set_window_opacity,
            commands::windowing::set_window_frameless,
            commands::windowing::window_minimize,
            commands::windowing::window_toggle_maximize,
            commands::windowing::window_close,
            commands::player::player_open,
            commands::player::player_play_queue,
            commands::player::player_play,
            commands::player::player_pause,
            commands::player::player_stop,
            commands::player::player_seek,
            commands::player::player_set_volume,
            commands::player::player_set_muted,
            commands::player::player_set_device,
            commands::player::player_next,
            commands::player::player_prev,
            commands::player::player_jump,
            commands::player::player_set_mode,
            commands::player::player_queue,
            commands::player::player_queue_add,
            commands::player::player_queue_play_next,
            commands::player::player_queue_remove,
            commands::player::player_queue_clear,
            commands::player::player_queue_move,
            commands::player::player_snapshot,
            commands::library::library_add_folder,
            commands::library::library_import_files,
            commands::library::library_scan_start,
            commands::library::library_scan_start_many,
            commands::library::library_remove_folder,
            commands::library::library_scan_status,
            commands::library::library_scan_pause,
            commands::library::library_scan_resume,
            commands::library::library_scan_cancel,
            commands::library::library_tracks,
            commands::library::library_track_count,
            commands::library::library_search,
            commands::library::library_move_track,
            commands::library::library_albums,
            commands::library::library_album_tracks,
            commands::library::library_album_artists,
            commands::library::library_album_artist_tracks,
            commands::library::library_artists,
            commands::library::library_artist_tracks,
            commands::library::library_album_cover,
            commands::library::library_genres,
            commands::library::library_genre_tracks,
            commands::library::library_years,
            commands::library::library_year_tracks,
            commands::library::library_folders,
            commands::library::library_folder_tracks,
            commands::lyrics::lyrics_load,
            commands::lyrics::desktop_lyrics_toggle,
            commands::settings::settings_get,
            commands::settings::settings_update,
            commands::library::playlist_list,
            commands::library::playlist_create,
            commands::library::playlist_rename,
            commands::library::playlist_delete,
            commands::library::playlist_items,
            commands::library::playlist_add_tracks,
            commands::library::playlist_add_paths,
            commands::library::playlist_copy,
            commands::library::playlist_reorder_all,
            commands::library::playlist_remove_item,
            commands::library::playlist_remove_items,
            commands::library::playlist_move_item,
            commands::library::playlist_reorder,
        ])
        .typ::<AppInfo>()
        .typ::<PingReply>()
        .typ::<TestTick>()
        .typ::<AudioDevice>()
        .typ::<AppPathsInfo>()
        .typ::<crate::diagnostics::CrashReport>()
        .typ::<PlayerStateDto>()
        .typ::<biu_ipc::QueueItemDto>()
        .typ::<biu_ipc::QueueSnapshotDto>()
        .typ::<LibraryScanDto>()
        .typ::<LibraryScanStatusDto>()
        .typ::<LibraryTrackDto>()
        .typ::<biu_ipc::PlaylistDto>()
        .typ::<biu_ipc::PlaylistItemDto>()
        .typ::<biu_ipc::AlbumDto>()
        .typ::<biu_ipc::ArtistDto>()
}

#[derive(Clone)]
pub struct AppPathsState(pub AppPaths);

fn restore_saved_position(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(dir) = app.path().app_config_dir() else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(dir.join(".window-state.json")) else {
        return;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    let Some(main) = value.get("main") else {
        return;
    };
    if main
        .get("maximized")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return;
    }
    let (Some(x), Some(y)) = (
        main.get("x").and_then(|v| v.as_i64()),
        main.get("y").and_then(|v| v.as_i64()),
    ) else {
        return;
    };
    let position = tauri::PhysicalPosition::new(x as i32, y as i32);
    let saved_size = tauri::PhysicalSize::new(
        main.get("width").and_then(|v| v.as_u64()).unwrap_or(960) as u32,
        main.get("height").and_then(|v| v.as_u64()).unwrap_or(680) as u32,
    );
    let size = window.outer_size().unwrap_or(saved_size);
    let size = if size.width == 0 || size.height == 0 {
        saved_size
    } else {
        size
    };
    if let Ok(monitors) = window.available_monitors() {
        let on_screen = monitors.is_empty()
            || monitors.iter().any(|m| {
                let mp = m.position();
                let ms = m.size();
                let left = position.x.max(mp.x);
                let top = position.y.max(mp.y);
                let right = (position.x + size.width as i32).min(mp.x + ms.width as i32);
                let bottom = (position.y + size.height as i32).min(mp.y + ms.height as i32);
                right > left && bottom > top
            });
        if !on_screen {
            tracing::warn!(x, y, ?size, "saved window position is off-screen; skipping");
            return;
        }
    }
    if let Err(err) = window.set_position(position) {
        tracing::warn!(%err, "cannot restore saved window position");
    } else {
        tracing::info!(x, y, "saved window position restored");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), bindings_path())
        .expect("failed to export TypeScript bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        // The updater never starts on its own: the frontend only calls it when
        // the user asks, so the app keeps its zero-background-egress promise.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
            let files: Vec<String> = args.into_iter().skip(1).collect();
            if !files.is_empty() {
                let _ = app.emit("single-instance:open", files);
            }
        }))
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            let exe = std::env::current_exe().map_err(|err| {
                std::io::Error::other(format!("cannot resolve executable: {err}"))
            })?;
            let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
            let paths = AppPaths::resolve(exe_dir);
            paths.ensure().map_err(|err| {
                std::io::Error::other(format!("cannot create app directories: {err}"))
            })?;
            diagnostics::install_panic_hook(paths.log_dir.clone());
            let (guard, log_dir) = logging::init(&paths.log_dir)
                .map_err(|err| std::io::Error::other(format!("logging init failed: {err}")))?;
            let position_handle = app.handle().clone();
            let _ = app.run_on_main_thread(move || restore_saved_position(&position_handle));
            let loaded = biu_core::load_settings(&paths.settings_file);
            if let Some(warning) = &loaded.warning {
                tracing::warn!(%warning, "settings recovered");
            }
            if !loaded.read_only && !paths.settings_file.exists() {
                biu_core::save_settings(&paths.settings_file, &loaded.settings).map_err(|err| {
                    std::io::Error::other(format!("cannot write default settings: {err}"))
                })?;
                tracing::info!(settings = %paths.settings_file.display(), "default settings written");
            }
            tracing::info!(
                portable = paths.portable,
                data_dir = %paths.data_dir.display(),
                log_dir = %log_dir.display(),
                "application paths resolved"
            );
            app.manage(guard);
            let database_file = paths.database_file.clone();
            let session_file = paths.data_dir.join("player-session.json");
            let progress_file = paths.data_dir.join("player-progress.json");
            let settings_file = paths.settings_file.clone();
            let covers_dir = paths.data_dir.join("covers");
            app.manage(AppPathsState(paths));
            app.manage(commands::player::AudioPlayerState::default());
            app.manage(commands::player::AudioQueueState(std::sync::Mutex::new(
                crate::queue::AudioQueue::new(session_file),
            )));
            app.manage(commands::player::AudioProgressState::new(progress_file));
            let library = match biu_library::Database::open(&database_file) {
                Ok(mut database) => {
                    database.set_cover_dir(&covers_dir);
                    Some(database)
                }
                Err(err) => {
                    tracing::error!(error = %err, "failed to open library database");
                    if matches!(err, biu_library::LibraryError::SchemaTooNew { .. }) {
                        tracing::warn!("refusing to replace a newer database with a backup");
                        None
                    } else {
                        restore_database_backup(&database_file, &covers_dir)
                    }
                }
            };
            app.manage(commands::settings::SettingsState::new(
                settings_file,
                loaded.settings.clone(),
            ));
            app.manage(commands::library::LibraryState::new(
                library,
                database_file.clone(),
            ));
            if let Some(library_state) = app.try_state::<commands::library::LibraryState>() {
                library_state.attach_app(app.handle().clone());
                library_state.restart_watch();
            }
            commands::player::restore_last_session(app.handle());
            commands::player::spawn_player_events(app.handle().clone());
            if let Err(err) = tray::setup_tray(app.handle()) {
                tracing::warn!(error = %err, "failed to create tray icon");
            }
            let tray_handle = app.handle().clone();
            app.listen("player:state", move |event| {
                tray::sync_state(&tray_handle, event.payload());
            });
            if let Some(window) = app.get_webview_window("main") {
                if loaded.settings.general.start_minimized {
                    let _ = window.hide();
                }
                let window_for_close = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_for_close.hide();
                    }
                });
            }
            println!("BiuPlayer logs: {}", log_dir.display());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Recover from a database that failed to open (usually a half-applied or
/// corrupt migration) by restoring the pre-migration `.bak` copy.
fn restore_database_backup(
    database_file: &std::path::Path,
    covers_dir: &std::path::Path,
) -> Option<biu_library::Database> {
    let backup = biu_library::backup_path(database_file);
    if !backup.exists() {
        tracing::warn!(path = %backup.display(), "no database backup to restore");
        return None;
    }
    if let Err(err) = std::fs::copy(&backup, database_file) {
        tracing::error!(error = %err, "failed to restore database backup");
        return None;
    }
    tracing::warn!(path = %backup.display(), "restored library database from backup");
    match biu_library::Database::open(database_file) {
        Ok(mut database) => {
            database.set_cover_dir(covers_dir);
            Some(database)
        }
        Err(err) => {
            tracing::error!(error = %err, "restored database still fails to open");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_typescript_bindings() {
        specta_builder()
            .export(Typescript::default(), bindings_path())
            .expect("bindings export");
    }
}

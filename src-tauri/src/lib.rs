pub mod commands;
pub mod models;
pub mod services;
pub mod state;
pub mod utils;

use state::AppState;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub fn run() {
    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            // Course
            commands::course::course_import,
            commands::course::course_get_all,
            commands::course::course_get_recent,
            commands::course::course_get,
            commands::course::course_delete,
            commands::course::course_rescan,
            commands::course::course_get_last,
            commands::course::course_rename,
            // Lesson
            commands::lesson::lesson_set_progress,
            commands::lesson::lesson_toggle_complete,
            commands::lesson::lessons_toggle_complete,
            // Notes
            commands::notes::note_get,
            commands::notes::note_save,
            // MPC
            commands::mpc::mpc_open_file,
            commands::mpc::mpc_command,
            commands::mpc::mpc_seek,
            commands::mpc::mpc_snapshot,
            commands::mpc::mpc_snapshot_to_clipboard,
            commands::mpc::mpc_detect,
            // Settings
            commands::settings::settings_get,
            commands::settings::settings_set,
            // Shell
            commands::shell::shell_open_path,
            commands::shell::shell_open_in_explorer,
            commands::shell::shell_open_in_vscode,
            commands::shell::shell_open_in_obsidian,
            commands::shell::shell_snap_assist,
            commands::shell::clipboard_copy,
            commands::shell::snapshot_save_base64,
            // File
            commands::file::file_read_text,
            commands::file::file_write_text,
            // Window Controls
            commands::window::window_minimize,
            commands::window::window_maximize,
            commands::window::window_close,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let state = app.state::<AppState>();

            let mpc = Arc::clone(&state.mpc);
            let watcher = Arc::clone(&state.watcher);
            let storage = Arc::clone(&state.storage);

            // Initialize MPC detection and auto-registry in background
            let h_init = handle.clone();
            tauri::async_runtime::spawn(async move {
                mpc.init().await;
                mpc.start_polling(h_init);
            });

            // Start file watching in background for all existing courses
            let h_watch = handle.clone();
            tauri::async_runtime::spawn(async move {
                let courses = storage.get_course_list();
                for course in courses {
                    watcher.watch(h_watch.clone(), &course.root_path, &course.id);
                }
            });

            // Configure Native System Tray
            let open_item = MenuItem::with_id(app, "tray_open", "Abrir Nada Republicano Player", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "tray_quit", "Sair", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .tooltip("Nada Republicano Player")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    match event.id().as_ref() {
                        "tray_open" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                            }
                        }
                        "tray_quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    match event {
                        TrayIconEvent::Click { button, button_state, .. } => {
                            if button == MouseButton::Left && button_state == MouseButtonState::Up {
                                let app = tray.app_handle();
                                if let Some(window) = app.get_webview_window("main") {
                                    let _ = window.show();
                                    let _ = window.unminimize();
                                    let _ = window.set_focus();
                                }
                            }
                        }
                        TrayIconEvent::DoubleClick { button, .. } => {
                            if button == MouseButton::Left {
                                let app = tray.app_handle();
                                if let Some(window) = app.get_webview_window("main") {
                                    let _ = window.show();
                                    let _ = window.unminimize();
                                    let _ = window.set_focus();
                                }
                            }
                        }
                        _ => {}
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            let _tray = tray_builder.build(app)?;

            // Register global OS hotkey Alt+S for instant frame screenshot (works even when MPC-HC or Obsidian is focused)
            let h_shortcut = handle.clone();
            let mpc_shortcut = Arc::clone(&state.mpc);
            let _ = app.global_shortcut().on_shortcut("Alt+S", move |app, _shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }
                let is_app_focused = app
                    .get_webview_window("main")
                    .and_then(|w| w.is_focused().ok())
                    .unwrap_or(false);

                if is_app_focused {
                    let _ = app.emit("shortcut:snapshot-trigger", ());
                } else {
                    let mpc_bg = Arc::clone(&mpc_shortcut);
                    let app_bg = h_shortcut.clone();
                    tauri::async_runtime::spawn(async move {
                        match mpc_bg.snapshot_to_clipboard().await {
                            Ok(()) => {
                                let _ = app_bg.emit(
                                    "shortcut:snapshot-result",
                                    serde_json::json!({ "success": true }),
                                );
                            }
                            Err(e) => {
                                let _ = app_bg.emit(
                                    "shortcut:snapshot-result",
                                    serde_json::json!({ "success": false, "error": e }),
                                );
                            }
                        }
                    });
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let state = app.state::<AppState>();
                let settings = state.storage.get_settings();
                let should_hide = settings.minimize_on_close.unwrap_or(true);
                if should_hide {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

use crate::state::AppState;
use tauri::{AppHandle, Manager, Window};

#[tauri::command]
pub async fn window_minimize(window: Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_maximize(window: Window) -> Result<(), String> {
    if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub async fn window_close(
    app: AppHandle,
    window: Window,
    minimize_on_close: Option<bool>,
) -> Result<(), String> {
    let should_hide = match minimize_on_close {
        Some(val) => val,
        None => {
            let state = app.state::<AppState>();
            let settings = state.storage.get_settings();
            settings.minimize_on_close.unwrap_or(true)
        }
    };

    if should_hide {
        window.hide().map_err(|e| e.to_string())
    } else {
        window.close().map_err(|e| e.to_string())
    }
}


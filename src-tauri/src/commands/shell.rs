use crate::models::{SaveSnapshotBase64Payload, SaveSnapshotBase64Result};
use crate::services::snap_assist::execute_snap_assist;
use crate::services::storage::chrono_like_now;
use crate::state::AppState;
use base64::Engine;
use std::fs;
use std::path::Path;
use std::process::Command;
use tauri::{AppHandle, State};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

fn clean_windows_path(p: &str) -> String {
    let mut cleaned = p.trim().trim_matches('"').replace('/', "\\");
    if cleaned.starts_with(r"\\?\") {
        cleaned = cleaned[4..].to_string();
    }
    cleaned
}

#[tauri::command]
pub async fn shell_open_path(file_path: String) -> Result<(), String> {
    let clean = clean_windows_path(&file_path);

    // 1. Try using the open crate (calls ShellExecuteW "open" directly on Windows)
    if let Ok(()) = open::that(&clean) {
        return Ok(());
    }

    // 2. Fallback using Windows cmd.exe /c start "" "filepath"
    #[cfg(windows)]
    {
        let mut cmd = Command::new("cmd.exe");
        cmd.args(["/c", "start", ""]);
        cmd.raw_arg(format!("\"{}\"", clean));
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.spawn().map_err(|e| format!("Failed to open path: {}", e))?;
        return Ok(());
    }

    #[cfg(not(windows))]
    Err("Failed to open file".to_string())
}

#[tauri::command]
pub async fn shell_open_in_explorer(file_path: String) -> Result<(), String> {
    let clean = clean_windows_path(&file_path);
    let path = Path::new(&clean);

    let mut cmd = Command::new("explorer.exe");

    #[cfg(windows)]
    {
        if path.is_dir() {
            cmd.raw_arg(format!("\"{}\"", clean));
        } else if path.exists() {
            cmd.raw_arg(format!("/select,\"{}\"", clean));
        } else if let Some(parent) = path.parent() {
            if parent.exists() {
                let parent_str = clean_windows_path(&parent.to_string_lossy());
                cmd.raw_arg(format!("\"{}\"", parent_str));
            } else {
                cmd.raw_arg(format!("\"{}\"", clean));
            }
        } else {
            cmd.raw_arg(format!("/select,\"{}\"", clean));
        }
    }

    #[cfg(not(windows))]
    {
        cmd.arg(&clean);
    }

    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn shell_open_in_vscode(
    folder_path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let settings = state.storage.get_settings();
    let vscode_cmd = if settings.vscode_command.is_empty() {
        "code".to_string()
    } else {
        settings.vscode_command
    };

    let mut cmd = Command::new("cmd.exe");
    cmd.args(["/c", &vscode_cmd, &folder_path]);

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn shell_open_in_obsidian(folder_path: String) -> Result<(), String> {
    let uri = format!("obsidian://open?path={}", urlencoding(&folder_path));
    let mut cmd = Command::new("cmd.exe");
    cmd.args(["/c", "start", "", &uri]);

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let _ = cmd.spawn();
    Ok(())
}

#[tauri::command]
pub async fn shell_snap_assist(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let settings = state.storage.get_settings();
    execute_snap_assist(&app, settings.snap_assist_ratio);
    Ok(())
}

#[tauri::command]
pub async fn clipboard_copy(text: String) -> Result<(), String> {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        cb.set_text(text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn snapshot_save_base64(
    payload: SaveSnapshotBase64Payload,
    state: State<'_, AppState>,
) -> Result<SaveSnapshotBase64Result, String> {
    let timestamp = chrono_like_now().replace([':', '.'], "-");
    let filename = format!("snap_{}_{}_{}.jpg", payload.lesson_id, payload.position_ms, timestamp);
    let snapshots_dir = state.storage.snapshots_dir(&payload.course_root_path);
    let save_path = snapshots_dir.join(&filename);

    let base64_str = if let Some(idx) = payload.data_url.find(',') {
        &payload.data_url[idx + 1..]
    } else {
        &payload.data_url
    };

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_str)
        .map_err(|e| format!("Invalid base64 data: {}", e))?;

    fs::write(&save_path, bytes).map_err(|e| e.to_string())?;

    let relative_path = format!(".course-hub/snapshots/{}", filename);
    let obsidian_link = format!("![[{}]]", filename);

    Ok(SaveSnapshotBase64Result {
        save_path: save_path.to_string_lossy().to_string(),
        relative_path,
        filename,
        obsidian_link,
    })
}

fn urlencoding(s: &str) -> String {
    let mut encoded = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(b as char)
            }
            _ => encoded.push_str(&format!("%{:02X}", b)),
        }
    }
    encoded
}


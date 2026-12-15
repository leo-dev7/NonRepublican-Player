use crate::models::FileReadTextPayload;
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileWriteTextPayload {
    pub file_path: String,
    pub content: String,
}

#[tauri::command]
pub async fn file_read_text(payload: FileReadTextPayload) -> Result<String, String> {
    fs::read_to_string(&payload.file_path).map_err(|e| format!("Failed to read file: {}", e))
}

#[tauri::command]
pub async fn file_write_text(payload: FileWriteTextPayload) -> Result<(), String> {
    if let Some(parent) = Path::new(&payload.file_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&payload.file_path, payload.content.as_bytes())
        .map_err(|e| format!("Failed to write file: {}", e))
}


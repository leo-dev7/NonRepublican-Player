use crate::models::{
    MpcCommandPayload, MpcOpenFilePayload, MpcSeekPayload, MpcSnapshotPayload, MpcSnapshotResult,
};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn mpc_open_file(
    payload: MpcOpenFilePayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .mpc
        .open_file(&payload.file_path, payload.start_ms, payload.lesson_id)
        .await
}

#[tauri::command]
pub async fn mpc_command(
    payload: MpcCommandPayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.mpc.send_command(payload.command, payload.position).await
}

#[tauri::command]
pub async fn mpc_seek(
    payload: MpcSeekPayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.mpc.seek(payload.position_ms).await
}

#[tauri::command]
pub async fn mpc_snapshot(
    payload: MpcSnapshotPayload,
    state: State<'_, AppState>,
) -> Result<MpcSnapshotResult, String> {
    state
        .mpc
        .take_snapshot(
            &payload.course_id,
            &payload.lesson_id,
            payload.position_ms,
            &payload.course_root_path,
        )
        .await
}

#[tauri::command]
pub async fn mpc_snapshot_to_clipboard(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    match state.mpc.snapshot_to_clipboard().await {
        Ok(()) => Ok(serde_json::json!({ "success": true })),
        Err(e) => Ok(serde_json::json!({ "success": false, "error": e })),
    }
}

#[tauri::command]
pub async fn mpc_detect(state: State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.mpc.detect_player().await)
}


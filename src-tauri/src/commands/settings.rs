use crate::models::AppSettings;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.storage.get_settings())
}

#[tauri::command]
pub async fn settings_set(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.storage.update_settings(settings)?;
    Ok(())
}


use crate::models::{Course, CourseListEntry};
use crate::state::AppState;
use std::path::Path;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn course_import(
    app: AppHandle,
    folder_path: String,
    state: State<'_, AppState>,
) -> Result<Course, String> {
    let course = state.scanner.scan_folder(&folder_path, true)?;
    state.storage.add_course_to_list(
        course.id.clone(),
        course.clean_title.clone(),
        course.root_path.clone(),
    );
    state.watcher.watch(app, &course.root_path, &course.id);
    Ok(course)
}

#[tauri::command]
pub async fn course_get_all(state: State<'_, AppState>) -> Result<Vec<Course>, String> {
    let list = state.storage.get_course_list();
    let mut courses = Vec::new();
    for entry in list {
        if Path::new(&entry.root_path).exists() {
            if let Ok(course) = state.scanner.scan_folder(&entry.root_path, false) {
                courses.push(course);
            }
        }
    }
    Ok(courses)
}

#[tauri::command]
pub async fn course_get_recent(state: State<'_, AppState>) -> Result<Vec<CourseListEntry>, String> {
    let list = state.storage.get_course_list();
    let valid: Vec<_> = list
        .into_iter()
        .filter(|c| Path::new(&c.root_path).exists())
        .collect();
    Ok(valid)
}

#[tauri::command]
pub async fn course_get(
    course_id: String,
    state: State<'_, AppState>,
) -> Result<Option<Course>, String> {
    let list = state.storage.get_course_list();
    let entry = list.into_iter().find(|c| c.id == course_id);

    if let Some(e) = entry {
        if Path::new(&e.root_path).exists() {
            state.storage.update_course_access(&course_id, Some(&e.root_path));
            state.mpc.set_active_course(Some(course_id));
            let course = state.scanner.scan_folder(&e.root_path, false)?;
            return Ok(Some(course));
        }
    }
    Ok(None)
}

#[tauri::command]
pub async fn course_delete(course_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.storage.remove_course_from_list(&course_id);
    state.scanner.invalidate_cache(None);
    Ok(())
}

#[tauri::command]
pub async fn course_rescan(
    course_id: String,
    state: State<'_, AppState>,
) -> Result<Course, String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    state.scanner.scan_folder(&entry.root_path, true)
}

#[tauri::command]
pub async fn course_get_last(
    state: State<'_, AppState>,
) -> Result<Option<serde_json::Value>, String> {
    let list = state.storage.get_course_list();
    let mut valid: Vec<_> = list
        .into_iter()
        .filter(|c| Path::new(&c.root_path).exists())
        .collect();

    valid.sort_by(|a, b| b.last_accessed_at.cmp(&a.last_accessed_at));

    if let Some(entry) = valid.first() {
        if let Ok(course) = state.scanner.scan_folder(&entry.root_path, false) {
            let last_lesson = course.last_lesson_id.clone();
            let last_pos = course.last_position_ms;
            return Ok(Some(serde_json::json!({
                "course": course,
                "lessonId": last_lesson,
                "positionMs": last_pos,
            })));
        }
    }

    Ok(None)
}

#[tauri::command]
pub async fn course_rename(
    course_id: String,
    title: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let clean = title.trim();
    if clean.is_empty() {
        return Ok(false);
    }
    match state.storage.rename_course(&course_id, clean) {
        Ok(Some(entry)) => {
            state.scanner.invalidate_cache(Some(&entry.root_path));
            Ok(true)
        }
        Ok(None) => Ok(false),
        Err(e) => Err(e),
    }
}


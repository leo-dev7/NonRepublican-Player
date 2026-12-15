use crate::models::{
    LessonProgressPayload, LessonProgressRecord, LessonTogglePayload, LessonsBatchTogglePayload,
};
use crate::services::storage::chrono_like_now;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn lesson_set_progress(
    payload: LessonProgressPayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == payload.course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    state.storage.update_course_hub(&entry.root_path, |hub| {
        if hub.course_id.is_empty() {
            hub.course_id = entry.id.clone();
        }
        if hub.title.is_empty() {
            hub.title = entry.title.clone();
        }

        let existing = hub
            .progress
            .get(&payload.lesson_id)
            .cloned()
            .unwrap_or(LessonProgressRecord {
                last_position_ms: 0,
                duration_ms: payload.duration_ms,
                is_completed: false,
                completed_at: None,
            });

        hub.last_lesson_id = Some(payload.lesson_id.clone());
        hub.last_position_ms = Some(payload.position_ms);

        hub.progress.insert(
            payload.lesson_id.clone(),
            LessonProgressRecord {
                last_position_ms: payload.position_ms,
                duration_ms: if payload.duration_ms > 0 {
                    payload.duration_ms
                } else {
                    existing.duration_ms
                },
                is_completed: existing.is_completed,
                completed_at: existing.completed_at,
            },
        );
    })?;

    state.scanner.invalidate_cache(Some(&entry.root_path));
    Ok(())
}

#[tauri::command]
pub async fn lesson_toggle_complete(
    payload: LessonTogglePayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == payload.course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    state.storage.update_course_hub(&entry.root_path, |hub| {
        if hub.course_id.is_empty() {
            hub.course_id = entry.id.clone();
        }
        if hub.title.is_empty() {
            hub.title = entry.title.clone();
        }

        let existing = hub
            .progress
            .get(&payload.lesson_id)
            .cloned()
            .unwrap_or(LessonProgressRecord {
                last_position_ms: 0,
                duration_ms: 0,
                is_completed: false,
                completed_at: None,
            });

        let completed_at = if payload.completed {
            Some(chrono_like_now())
        } else {
            None
        };

        hub.progress.insert(
            payload.lesson_id.clone(),
            LessonProgressRecord {
                last_position_ms: existing.last_position_ms,
                duration_ms: existing.duration_ms,
                is_completed: payload.completed,
                completed_at,
            },
        );
    })?;

    state.scanner.invalidate_cache(Some(&entry.root_path));
    Ok(())
}

#[tauri::command]
pub async fn lessons_toggle_complete(
    payload: LessonsBatchTogglePayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == payload.course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    let now = chrono_like_now();

    state.storage.update_course_hub(&entry.root_path, |hub| {
        if hub.course_id.is_empty() {
            hub.course_id = entry.id.clone();
        }
        if hub.title.is_empty() {
            hub.title = entry.title.clone();
        }

        for lesson_id in &payload.lesson_ids {
            let existing = hub
                .progress
                .get(lesson_id)
                .cloned()
                .unwrap_or(LessonProgressRecord {
                    last_position_ms: 0,
                    duration_ms: 0,
                    is_completed: false,
                    completed_at: None,
                });

            let completed_at = if payload.completed {
                Some(now.clone())
            } else {
                None
            };

            hub.progress.insert(
                lesson_id.clone(),
                LessonProgressRecord {
                    last_position_ms: existing.last_position_ms,
                    duration_ms: existing.duration_ms,
                    is_completed: payload.completed,
                    completed_at,
                },
            );
        }
    })?;

    state.scanner.invalidate_cache(Some(&entry.root_path));
    Ok(())
}


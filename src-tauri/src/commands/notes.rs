use crate::models::{LessonNote, NoteGetPayload, NoteSavePayload, NoteSummaryRecord};
use crate::services::storage::chrono_like_now;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn note_get(
    payload: NoteGetPayload,
    state: State<'_, AppState>,
) -> Result<LessonNote, String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == payload.course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    let content = state
        .storage
        .load_note(&entry.root_path, &payload.lesson_id);

    Ok(LessonNote {
        lesson_id: payload.lesson_id,
        course_id: payload.course_id,
        markdown_content: content,
        snapshots: Vec::new(),
        updated_at: chrono_like_now(),
    })
}

#[tauri::command]
pub async fn note_save(
    payload: NoteSavePayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let list = state.storage.get_course_list();
    let entry = list
        .into_iter()
        .find(|c| c.id == payload.course_id)
        .ok_or_else(|| "Course not found".to_string())?;

    state
        .storage
        .save_note(&entry.root_path, &payload.lesson_id, &payload.content);

    let snapshots_count = payload.content.matches("![[").count();
    let lesson_id = payload.lesson_id.clone();

    state.storage.update_course_hub(&entry.root_path, |hub| {
        if hub.course_id.is_empty() {
            hub.course_id = entry.id.clone();
        }
        if hub.title.is_empty() {
            hub.title = entry.title.clone();
        }
        hub.notes_summary.insert(
            lesson_id,
            NoteSummaryRecord {
                updated_at: chrono_like_now(),
                snapshots_count,
            },
        );
    })?;

    state.scanner.invalidate_cache(Some(&entry.root_path));
    Ok(())
}


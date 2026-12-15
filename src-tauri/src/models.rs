use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── Course types ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseListEntry {
    pub id: String,
    pub title: String,
    pub root_path: String,
    pub last_accessed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AttachmentKind {
    Pdf,
    Code,
    Archive,
    Text,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lesson_id: Option<String>,
    pub filename: String,
    pub clean_title: String,
    pub relative_path: String,
    pub absolute_path: String,
    pub extension: String,
    pub kind: AttachmentKind,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub id: String,
    pub module_id: String,
    pub original_filename: String,
    pub clean_title: String,
    pub relative_path: String,
    pub absolute_path: String,
    pub extension: String,
    pub order: usize,
    pub duration_ms: u64,
    pub last_position_ms: u64,
    pub is_completed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_path: Option<String>,
    pub attachments: Vec<Attachment>,
    pub has_notes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Module {
    pub id: String,
    pub title: String,
    pub clean_title: String,
    pub relative_path: String,
    pub order: i32,
    pub lessons: Vec<Lesson>,
    pub attachments: Vec<Attachment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_modules: Option<Vec<Module>>,
    pub total_duration_ms: u64,
    pub completed_lessons_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CourseMetadata {
    pub description: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub cover_image_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub id: String,
    pub title: String,
    pub clean_title: String,
    pub root_path: String,
    pub created_at: String,
    pub last_accessed_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_lesson_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_position_ms: Option<u64>,
    pub total_duration_ms: u64,
    pub completed_lessons_count: usize,
    pub total_lessons_count: usize,
    pub modules: Vec<Module>,
    pub attachments: Vec<Attachment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CourseMetadata>,
}

// ── Course Hub persistence ───────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonProgressRecord {
    pub last_position_ms: u64,
    pub duration_ms: u64,
    pub is_completed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSummaryRecord {
    pub updated_at: String,
    pub snapshots_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseHubStorageFile {
    pub version: u32,
    pub course_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_lesson_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_position_ms: Option<u64>,
    #[serde(default)]
    pub progress: HashMap<String, LessonProgressRecord>,
    #[serde(default)]
    pub notes_summary: HashMap<String, NoteSummaryRecord>,
}

impl Default for CourseHubStorageFile {
    fn default() -> Self {
        Self {
            version: 1,
            course_id: String::new(),
            title: String::new(),
            custom_title: None,
            last_lesson_id: None,
            last_position_ms: None,
            progress: HashMap::new(),
            notes_summary: HashMap::new(),
        }
    }
}

// ── Notes ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotInfo {
    pub id: String,
    pub timestamp_ms: u64,
    pub time_formatted: String,
    pub relative_path: String,
    pub absolute_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonNote {
    pub lesson_id: String,
    pub course_id: String,
    pub markdown_content: String,
    pub snapshots: Vec<SnapshotInfo>,
    pub updated_at: String,
}

// ── Settings ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub mpc_custom_path: String,
    pub mpc_player_type: String, // "mpc-hc" | "mpc-be" | "auto"
    pub web_server_port: u16,
    pub auto_config_registry: bool,
    pub polling_interval_ms: u64,
    pub auto_play_next: bool,
    pub auto_complete_percent: f64,
    pub auto_play_next_percent: f64,
    pub snap_assist_ratio: f64,
    pub theme: String,
    pub vscode_command: String,
    pub minimize_on_close: Option<bool>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            mpc_custom_path: String::new(),
            mpc_player_type: "auto".to_string(),
            web_server_port: 13579,
            auto_config_registry: true,
            polling_interval_ms: 1000,
            auto_play_next: true,
            auto_complete_percent: 90.0,
            auto_play_next_percent: 99.0,
            snap_assist_ratio: 0.5,
            theme: "dark".to_string(),
            vscode_command: "code".to_string(),
            minimize_on_close: Some(true),
        }
    }
}

// ── MPC Live State ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcLiveState {
    pub connected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_executable: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_lesson_id: Option<String>,
    pub state: String, // "stopped" | "paused" | "playing" | "disconnected"
    pub position_ms: u64,
    pub duration_ms: u64,
    pub position_formatted: String,
    pub duration_formatted: String,
    pub percent: f64,
    pub playback_rate: f64,
    pub volume: u32,
    pub muted: bool,
    pub always_on_top: bool,
    pub autoplay_next: bool,
}

impl Default for MpcLiveState {
    fn default() -> Self {
        Self {
            connected: false,
            player_executable: None,
            active_file_path: None,
            active_lesson_id: None,
            state: "disconnected".to_string(),
            position_ms: 0,
            duration_ms: 0,
            position_formatted: "00:00:00".to_string(),
            duration_formatted: "00:00:00".to_string(),
            percent: 0.0,
            playback_rate: 1.0,
            volume: 100,
            muted: false,
            always_on_top: false,
            autoplay_next: true,
        }
    }
}

// ── Payloads ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonProgressPayload {
    pub course_id: String,
    pub lesson_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonTogglePayload {
    pub course_id: String,
    pub lesson_id: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonsBatchTogglePayload {
    pub course_id: String,
    pub lesson_ids: Vec<String>,
    pub completed: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteGetPayload {
    pub course_id: String,
    pub lesson_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSavePayload {
    pub course_id: String,
    pub lesson_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcOpenFilePayload {
    pub file_path: String,
    pub start_ms: Option<u64>,
    pub lesson_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcCommandPayload {
    pub command: i32,
    pub position: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcSeekPayload {
    pub position_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcSnapshotPayload {
    pub course_id: String,
    pub lesson_id: String,
    pub position_ms: u64,
    pub course_root_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MpcSnapshotResult {
    pub snapshot_path: String,
    pub relative_path: String,
    pub markdown_snippet: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileReadTextPayload {
    pub file_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSnapshotBase64Payload {
    pub course_root_path: String,
    pub lesson_id: String,
    pub position_ms: u64,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSnapshotBase64Result {
    pub save_path: String,
    pub relative_path: String,
    pub filename: String,
    pub obsidian_link: String,
}


use crate::models::{
    AppSettings, CourseHubStorageFile, CourseListEntry,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalStore {
    #[serde(default)]
    pub courses: Vec<CourseListEntry>,
    #[serde(default)]
    pub settings: AppSettings,
}

impl Default for GlobalStore {
    fn default() -> Self {
        Self {
            courses: Vec::new(),
            settings: AppSettings::default(),
        }
    }
}

pub struct StorageService {
    primary_store_path: PathBuf,
    legacy_store_path: Option<PathBuf>,
    global_lock: Mutex<()>,
    hub_lock: Mutex<()>,
}

impl StorageService {
    pub fn new() -> Self {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        let primary_dir = Path::new(&appdata).join("nada-republicano-player");
        let legacy_dir = Path::new(&appdata).join("udemy-pobre");

        let primary_path = primary_dir.join("course-hub.json");
        let legacy_path = legacy_dir.join("course-hub.json");

        // Ensure primary directory exists
        let _ = fs::create_dir_all(&primary_dir);

        // If primary file doesn't exist but legacy does, copy legacy to primary
        if !primary_path.exists() && legacy_path.exists() {
            let _ = fs::copy(&legacy_path, &primary_path);
        }

        Self {
            primary_store_path: primary_path,
            legacy_store_path: if legacy_path.exists() {
                Some(legacy_path)
            } else {
                None
            },
            global_lock: Mutex::new(()),
            hub_lock: Mutex::new(()),
        }
    }

    fn atomic_write_file(path: &Path, content: &str) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp_name = format!(
            "{}.tmp",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("storage")
        );
        let tmp_path = path.with_file_name(tmp_name);
        if fs::write(&tmp_path, content).is_ok() {
            if fs::rename(&tmp_path, path).is_ok() {
                return Ok(());
            }
            let _ = fs::remove_file(&tmp_path);
        }
        fs::write(path, content).map_err(|e| e.to_string())
    }

    // ── Global Store operations ──────────────────────────────────────────────

    fn load_global_store_unlocked(&self) -> GlobalStore {
        if self.primary_store_path.exists() {
            if let Ok(content) = fs::read_to_string(&self.primary_store_path) {
                if let Ok(store) = serde_json::from_str::<GlobalStore>(&content) {
                    return store;
                }
            }
        }

        if let Some(ref legacy) = self.legacy_store_path {
            if legacy.exists() {
                if let Ok(content) = fs::read_to_string(legacy) {
                    if let Ok(store) = serde_json::from_str::<GlobalStore>(&content) {
                        return store;
                    }
                }
            }
        }

        GlobalStore::default()
    }

    fn save_global_store_unlocked(&self, store: &GlobalStore) -> Result<(), String> {
        let json = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
        Self::atomic_write_file(&self.primary_store_path, &json)?;

        // Sync legacy if it was present
        if let Some(ref legacy) = self.legacy_store_path {
            let _ = Self::atomic_write_file(legacy, &json);
        }

        Ok(())
    }

    pub fn load_global_store(&self) -> GlobalStore {
        let _guard = self.global_lock.lock().unwrap();
        self.load_global_store_unlocked()
    }

    pub fn save_global_store(&self, store: &GlobalStore) -> Result<(), String> {
        let _guard = self.global_lock.lock().unwrap();
        self.save_global_store_unlocked(store)
    }

    pub fn get_course_list(&self) -> Vec<CourseListEntry> {
        self.load_global_store().courses
    }

    pub fn add_course_to_list(&self, id: String, title: String, root_path: String) {
        let _guard = self.global_lock.lock().unwrap();
        let mut store = self.load_global_store_unlocked();
        let norm_new = root_path.trim().replace('\\', "/").to_lowercase();

        // If the course already had a custom/modified title in the store, preserve it
        let existing_title = store.courses.iter().find(|c| {
            c.id == id || c.root_path.trim().replace('\\', "/").to_lowercase() == norm_new
        }).map(|c| c.title.clone());

        store.courses.retain(|c| {
            c.id != id && c.root_path.trim().replace('\\', "/").to_lowercase() != norm_new
        });

        let final_title = existing_title.unwrap_or(title);

        let entry = CourseListEntry {
            id,
            title: final_title,
            root_path,
            last_accessed_at: chrono_like_now(),
        };

        store.courses.insert(0, entry);
        let _ = self.save_global_store_unlocked(&store);
    }

    pub fn rename_course(&self, course_id: &str, new_title: &str) -> Result<Option<CourseListEntry>, String> {
        let clean = new_title.trim();
        if clean.is_empty() {
            return Ok(None);
        }

        let entry = {
            let _guard = self.global_lock.lock().unwrap();
            let mut store = self.load_global_store_unlocked();
            let norm_target = course_id.trim().replace('\\', "/").to_lowercase();

            let index = store.courses.iter().position(|c| {
                c.id == course_id || c.root_path.trim().replace('\\', "/").to_lowercase() == norm_target
            });

            if let Some(idx) = index {
                store.courses[idx].title = clean.to_string();
                let entry = store.courses[idx].clone();
                self.save_global_store_unlocked(&store)?;
                Some(entry)
            } else {
                None
            }
        };

        if let Some(entry) = entry {
            // Also update portable .course-hub.json under hub_lock
            let _ = self.update_course_hub(&entry.root_path, |hub| {
                if hub.course_id.is_empty() {
                    hub.course_id = entry.id.clone();
                }
                hub.title = clean.to_string();
                hub.custom_title = Some(clean.to_string());
            });
            Ok(Some(entry))
        } else {
            Ok(None)
        }
    }

    pub fn remove_course_from_list(&self, course_id: &str) {
        let _guard = self.global_lock.lock().unwrap();
        let mut store = self.load_global_store_unlocked();
        let norm_target = course_id.trim().replace('\\', "/").to_lowercase();

        store.courses.retain(|c| {
            if c.id == course_id {
                return false;
            }
            if c.root_path.trim().replace('\\', "/").to_lowercase() == norm_target {
                return false;
            }
            true
        });

        let _ = self.save_global_store_unlocked(&store);
    }

    pub fn update_course_access(&self, course_id: &str, root_path: Option<&str>) {
        let _guard = self.global_lock.lock().unwrap();
        let mut store = self.load_global_store_unlocked();
        let norm_target = root_path
            .map(|p| p.trim().replace('\\', "/").to_lowercase())
            .unwrap_or_default();

        let index = store.courses.iter().position(|c| {
            if c.id == course_id {
                return true;
            }
            if !norm_target.is_empty()
                && c.root_path.trim().replace('\\', "/").to_lowercase() == norm_target
            {
                return true;
            }
            false
        });

        if let Some(idx) = index {
            let mut entry = store.courses.remove(idx);
            entry.id = course_id.to_string();
            entry.last_accessed_at = chrono_like_now();
            store.courses.insert(0, entry);
            let _ = self.save_global_store_unlocked(&store);
        }
    }

    pub fn get_settings(&self) -> AppSettings {
        self.load_global_store().settings
    }

    pub fn update_settings(&self, partial: AppSettings) -> Result<AppSettings, String> {
        let _guard = self.global_lock.lock().unwrap();
        let mut store = self.load_global_store_unlocked();
        store.settings = partial;
        self.save_global_store_unlocked(&store)?;
        Ok(store.settings)
    }

    // ── Per-course Portable Storage (.course-hub.json) ───────────────────────

    fn load_course_hub_unlocked(&self, course_root_path: &str) -> Option<CourseHubStorageFile> {
        let path = Path::new(course_root_path).join(".course-hub.json");
        if !path.exists() {
            return None;
        }
        let content = fs::read_to_string(&path).ok()?;
        serde_json::from_str(&content).ok()
    }

    fn save_course_hub_unlocked(&self, course_root_path: &str, hub: &CourseHubStorageFile) -> Result<(), String> {
        let path = Path::new(course_root_path).join(".course-hub.json");
        let json = serde_json::to_string_pretty(hub).map_err(|e| e.to_string())?;
        Self::atomic_write_file(&path, &json)
    }

    pub fn load_course_hub(&self, course_root_path: &str) -> Option<CourseHubStorageFile> {
        let _guard = self.hub_lock.lock().unwrap();
        self.load_course_hub_unlocked(course_root_path)
    }

    pub fn save_course_hub(&self, course_root_path: &str, hub: &CourseHubStorageFile) {
        let _guard = self.hub_lock.lock().unwrap();
        let _ = self.save_course_hub_unlocked(course_root_path, hub);
    }

    pub fn update_course_hub<F>(&self, course_root_path: &str, f: F) -> Result<(), String>
    where
        F: FnOnce(&mut CourseHubStorageFile),
    {
        let _guard = self.hub_lock.lock().unwrap();
        let path = Path::new(course_root_path).join(".course-hub.json");
        let mut hub = if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) if !content.trim().is_empty() => {
                    serde_json::from_str::<CourseHubStorageFile>(&content)
                        .map_err(|e| format!("Failed to parse .course-hub.json: {}", e))?
                }
                Ok(_) => CourseHubStorageFile::default(),
                Err(e) => return Err(format!("Failed to read .course-hub.json: {}", e)),
            }
        } else {
            CourseHubStorageFile::default()
        };

        f(&mut hub);
        self.save_course_hub_unlocked(course_root_path, &hub)
    }

    // ── Notes & Snapshots ────────────────────────────────────────────────────

    pub fn notes_dir(&self, course_root_path: &str) -> PathBuf {
        let dir = Path::new(course_root_path).join(".course-hub").join("notes");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn snapshots_dir(&self, course_root_path: &str) -> PathBuf {
        let dir = Path::new(course_root_path)
            .join(".course-hub")
            .join("snapshots");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn load_note(&self, course_root_path: &str, lesson_id: &str) -> String {
        let note_file = self.notes_dir(course_root_path).join(format!("{}.md", lesson_id));
        if !note_file.exists() {
            return String::new();
        }
        fs::read_to_string(note_file).unwrap_or_default()
    }

    pub fn save_note(&self, course_root_path: &str, lesson_id: &str, content: &str) {
        let note_file = self.notes_dir(course_root_path).join(format!("{}.md", lesson_id));
        let _ = fs::write(note_file, content);
    }
}

pub fn chrono_like_now() -> String {
    use std::time::SystemTime;
    let now = SystemTime::now();
    let duration = now.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let secs = duration.as_secs();

    // Compute basic ISO 8601 string: YYYY-MM-DDTHH:MM:SS.sssZ
    let days = secs / 86400;
    let day_secs = secs % 86400;
    let hours = day_secs / 3600;
    let minutes = (day_secs % 3600) / 60;
    let seconds = day_secs % 60;
    let millis = duration.subsec_millis();

    // Civil day from days since 1970-01-01
    let (year, month, day) = days_to_ymd(days as i64);

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year, month, day, hours, minutes, seconds, millis
    )
}

fn days_to_ymd(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1024 + doe / 1461 - doe / 142401) / 365;
    let y = yoe as i32 + era as i32 * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}


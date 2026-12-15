use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{new_debouncer, DebouncedEvent, Debouncer};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub struct FileWatcherService {
    watchers: Arc<Mutex<HashMap<String, Debouncer<RecommendedWatcher>>>>,
}

impl FileWatcherService {
    pub fn new() -> Self {
        Self {
            watchers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn watch(&self, app: AppHandle, root_path: &str, course_id: &str) {
        let path = Path::new(root_path);
        if !path.exists() {
            return;
        }

        let mut watchers = self.watchers.lock().unwrap();
        // Remove existing if any
        watchers.remove(course_id);

        let app_clone = app.clone();
        let cid = course_id.to_string();

        let debouncer_res = new_debouncer(
            Duration::from_millis(500),
            move |res: Result<Vec<DebouncedEvent>, _>| {
                if let Ok(events) = res {
                    let has_valid_changes = events.iter().any(|e| {
                        let p = e.path.to_string_lossy();
                        !p.contains(".course-hub") && !p.contains(".git") && !p.ends_with(".tmp")
                    });

                    if has_valid_changes {
                        let _ = app_clone.emit(
                            "watcher:changed",
                            serde_json::json!({ "courseId": cid }),
                        );
                    }
                }
            },
        );

        if let Ok(mut debouncer) = debouncer_res {
            if debouncer
                .watcher()
                .watch(path, RecursiveMode::Recursive)
                .is_ok()
            {
                watchers.insert(course_id.to_string(), debouncer);
            }
        }
    }

    pub fn unwatch_all(&self) {
        let mut watchers = self.watchers.lock().unwrap();
        watchers.clear();
    }
}


use crate::models::{MpcLiveState, MpcSnapshotResult};
use crate::services::registry::configure_mpc_registry;
use crate::services::storage::{chrono_like_now, StorageService};
use crate::utils::image_utils::process_mpc_snapshot;
use reqwest::Client;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct MpcBridgeService {
    client: Client,
    port: u16,
    detected_path: Arc<Mutex<Option<String>>>,
    current_state: Arc<Mutex<MpcLiveState>>,
    active_course_id: Arc<Mutex<Option<String>>>,
    active_lesson_id: Arc<Mutex<Option<String>>>,
    auto_complete_triggered: Arc<Mutex<bool>>,
    auto_play_next_triggered: Arc<Mutex<bool>>,
    polling_active: Arc<Mutex<bool>>,
    storage: Arc<StorageService>,
}

impl MpcBridgeService {
    pub fn new(storage: Arc<StorageService>) -> Self {
        let settings = storage.get_settings();
        Self {
            client: Client::builder()
                .timeout(Duration::from_millis(1500))
                .build()
                .unwrap_or_default(),
            port: settings.web_server_port,
            detected_path: Arc::new(Mutex::new(None)),
            current_state: Arc::new(Mutex::new(MpcLiveState::default())),
            active_course_id: Arc::new(Mutex::new(None)),
            active_lesson_id: Arc::new(Mutex::new(None)),
            auto_complete_triggered: Arc::new(Mutex::new(false)),
            auto_play_next_triggered: Arc::new(Mutex::new(false)),
            polling_active: Arc::new(Mutex::new(false)),
            storage,
        }
    }

    pub async fn init(&self) {
        let path = self.detect_player().await;
        if let Some(ref exe) = path {
            *self.detected_path.lock().unwrap() = Some(exe.clone());

            let ptype = if exe.to_lowercase().contains("mpc-be") {
                "mpc-be"
            } else {
                "mpc-hc"
            };

            let settings = self.storage.get_settings();
            if settings.auto_config_registry {
                let _ = configure_mpc_registry(ptype, self.port).await;
            }
        }
    }

    pub fn set_active_course(&self, course_id: Option<String>) {
        *self.active_course_id.lock().unwrap() = course_id;
    }

    pub fn is_connected(&self) -> bool {
        self.current_state.lock().unwrap().connected
    }

    pub fn set_active_lesson(&self, lesson_id: Option<String>) {
        *self.active_lesson_id.lock().unwrap() = lesson_id;
    }

    pub fn get_detected_path(&self) -> Option<String> {
        self.detected_path.lock().unwrap().clone()
    }

    pub fn get_state(&self) -> MpcLiveState {
        self.current_state.lock().unwrap().clone()
    }

    pub async fn detect_player(&self) -> Option<String> {
        let settings = self.storage.get_settings();
        if !settings.mpc_custom_path.is_empty() && Path::new(&settings.mpc_custom_path).exists() {
            return Some(settings.mpc_custom_path.clone());
        }

        // Query Windows Registry
        let reg_queries = [
            (r"HKCU\Software\MPC-HC\MPC-HC", "ExePath"),
            (r"HKLM\Software\MPC-HC\MPC-HC", "ExePath"),
            (r"HKCU\Software\MPC-BE\MPC-BE", "ExePath"),
            (r"HKLM\Software\MPC-BE\MPC-BE", "ExePath"),
            (r"HKCU\Software\MPC-BE", "ExePath"),
            (r"HKLM\Software\MPC-BE", "ExePath"),
        ];

        for (key, val) in reg_queries {
            if let Some(p) = query_registry(key, Some(val)) {
                if Path::new(&p).exists() {
                    return Some(p);
                }
            }
        }

        // Common candidate paths
        let candidates = get_candidate_paths();
        for p in candidates {
            if Path::new(&p).exists() {
                return Some(p);
            }
        }

        // App Paths
        let app_names = ["mpc-hc64.exe", "mpc-hc.exe", "mpc-be64.exe", "mpc-be.exe"];
        for name in app_names {
            let key = format!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}", name);
            if let Some(p) = query_registry(&key, None) {
                if Path::new(&p).exists() {
                    return Some(p);
                }
            }
        }

        None
    }

    pub async fn open_file(&self, file_path: &str, start_ms: Option<u64>, lesson_id: Option<String>) -> Result<(), String> {
        let exe = self
            .detect_player()
            .await
            .ok_or_else(|| "MPC player executable not found".to_string())?;

        if let Some(lid) = lesson_id {
            self.set_active_lesson(Some(lid));
        }

        let mut cmd = Command::new(&exe);
        cmd.arg(file_path);

        if let Some(ms) = start_ms {
            if ms > 0 {
                cmd.arg("/start");
                cmd.arg(ms.to_string());
            }
        }

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub async fn send_command(&self, command: i32, position: Option<String>) -> Result<(), String> {
        let url = if command == -1 {
            let pos = position.unwrap_or_else(|| "00:00:00".to_string());
            format!("http://127.0.0.1:{}/command.html?wm_command=-1&position={}", self.port, pos)
        } else {
            format!("http://127.0.0.1:{}/command.html?wm_command={}", self.port, command)
        };

        self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub async fn seek(&self, position_ms: u64) -> Result<(), String> {
        let pos_str = format_time(position_ms);
        self.send_command(-1, Some(pos_str)).await
    }

    pub async fn take_snapshot(
        &self,
        _course_id: &str,
        lesson_id: &str,
        position_ms: u64,
        course_root_path: &str,
    ) -> Result<MpcSnapshotResult, String> {
        let url = format!("http://127.0.0.1:{}/snapshot.jpg", self.port);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to download MPC snapshot: {}", e))?;

        let raw_bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Failed to read snapshot bytes: {}", e))?;

        let processed_jpeg = process_mpc_snapshot(&raw_bytes)?;

        let timestamp = chrono_like_now().replace([':', '.'], "-");
        let filename = format!("{}_{}_{}.jpg", lesson_id, position_ms, timestamp);

        let snapshots_dir = self.storage.snapshots_dir(course_root_path);
        let save_path = snapshots_dir.join(&filename);

        fs::write(&save_path, processed_jpeg)
            .map_err(|e| format!("Failed to write snapshot file: {}", e))?;

        let relative_path = format!(".course-hub/snapshots/{}", filename);
        let markdown_snippet = format!("![[{filename}]]\n");

        Ok(MpcSnapshotResult {
            snapshot_path: save_path.to_string_lossy().to_string(),
            relative_path,
            markdown_snippet,
        })
    }

    pub async fn snapshot_to_clipboard(&self) -> Result<(), String> {
        let url = format!("http://127.0.0.1:{}/snapshot.jpg", self.port);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let raw_bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        process_mpc_snapshot(&raw_bytes)?;
        Ok(())
    }

    pub fn start_polling(&self, app: AppHandle) {
        let mut active = self.polling_active.lock().unwrap();
        if *active {
            return;
        }
        *active = true;

        let client = self.client.clone();
        let port = self.port;
        let current_state = Arc::clone(&self.current_state);
        let polling_active = Arc::clone(&self.polling_active);
        let detected_path = Arc::clone(&self.detected_path);
        let active_lesson_id = Arc::clone(&self.active_lesson_id);
        let active_course_id = Arc::clone(&self.active_course_id);
        let auto_complete_triggered = Arc::clone(&self.auto_complete_triggered);
        let auto_play_next_triggered = Arc::clone(&self.auto_play_next_triggered);
        let storage = Arc::clone(&self.storage);

        tokio::spawn(async move {
            let url = format!("http://127.0.0.1:{}/variables.html", port);

            while *polling_active.lock().unwrap() {
                let settings = storage.get_settings();
                let interval = Duration::from_millis(settings.polling_interval_ms.max(500));

                match client.get(&url).send().await {
                    Ok(resp) => {
                        if let Ok(html) = resp.text().await {
                            let mut state = parse_mpc_variables(&html);
                            state.connected = true;
                            state.player_executable = detected_path.lock().unwrap().clone();
                            state.active_lesson_id = active_lesson_id.lock().unwrap().clone();

                            *current_state.lock().unwrap() = state.clone();
                            let _ = app.emit("mpc:state-update", &state);

                            // Auto-complete logic
                            if state.connected
                                && state.duration_ms > 0
                                && state.active_lesson_id.is_some()
                                && state.percent >= settings.auto_complete_percent
                            {
                                let mut trg = auto_complete_triggered.lock().unwrap();
                                if !*trg {
                                    *trg = true;
                                    mark_lesson_complete(&storage, &active_course_id, &state);
                                }
                            }

                            // Auto-play next logic
                            if settings.auto_play_next
                                && state.connected
                                && state.duration_ms > 0
                                && state.active_lesson_id.is_some()
                                && state.percent >= settings.auto_play_next_percent
                            {
                                let mut trg = auto_play_next_triggered.lock().unwrap();
                                if !*trg {
                                    *trg = true;
                                    // Play next handled via command / UI
                                }
                            }

                            // Reset triggers when a new file starts
                            if state.percent < 5.0 {
                                *auto_complete_triggered.lock().unwrap() = false;
                                *auto_play_next_triggered.lock().unwrap() = false;
                            }
                        }
                    }
                    Err(_) => {
                        let mut state = MpcLiveState::default();
                        state.connected = false;
                        state.state = "disconnected".to_string();
                        *current_state.lock().unwrap() = state.clone();
                        let _ = app.emit("mpc:state-update", &state);
                    }
                }

                tokio::time::sleep(interval).await;
            }
        });
    }

    pub fn stop_polling(&self) {
        *self.polling_active.lock().unwrap() = false;
    }
}

fn mark_lesson_complete(
    storage: &StorageService,
    active_course_id: &Arc<Mutex<Option<String>>>,
    state: &MpcLiveState,
) {
    let course_id = match active_course_id.lock().unwrap().clone() {
        Some(id) => id,
        None => return,
    };
    let lesson_id = match state.active_lesson_id.as_ref() {
        Some(id) => id.clone(),
        None => return,
    };

    let list = storage.get_course_list();
    if let Some(entry) = list.iter().find(|c| c.id == course_id) {
        let _ = storage.update_course_hub(&entry.root_path, |hub| {
            if hub.course_id.is_empty() {
                hub.course_id = entry.id.clone();
            }
            if hub.title.is_empty() {
                hub.title = entry.title.clone();
            }
            let record = crate::models::LessonProgressRecord {
                last_position_ms: state.position_ms,
                duration_ms: state.duration_ms,
                is_completed: true,
                completed_at: Some(chrono_like_now()),
            };
            hub.progress.insert(lesson_id, record);
        });
    }
}

fn parse_mpc_variables(html: &str) -> MpcLiveState {
    let mut vars = HashMap::new();
    let re = regex::Regex::new(r#"<p id="([^"]+)">([^<]*)</p>"#).unwrap();

    for cap in re.captures_iter(html) {
        let key = cap[1].to_lowercase();
        let val = cap[2].trim().to_string();
        vars.insert(key, val);
    }

    let state_code = vars.get("state").map(|s| s.as_str()).unwrap_or("0");
    let state_str = match state_code {
        "2" => "playing",
        "1" => "paused",
        "0" | "-1" => "stopped",
        _ => "stopped",
    };

    let pos_ms: u64 = vars
        .get("position")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let dur_ms: u64 = vars
        .get("duration")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let percent = if dur_ms > 0 {
        ((pos_ms as f64 / dur_ms as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let file_path = vars.get("filepath").cloned();
    let volume: u32 = vars
        .get("volumelevel")
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let muted = vars.get("muted").map(|v| v == "1").unwrap_or(false);
    let playback_rate: f64 = vars
        .get("playbackrate")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);

    MpcLiveState {
        connected: true,
        player_executable: None,
        active_file_path: file_path,
        active_lesson_id: None,
        state: state_str.to_string(),
        position_ms: pos_ms,
        duration_ms: dur_ms,
        position_formatted: format_time(pos_ms),
        duration_formatted: format_time(dur_ms),
        percent,
        playback_rate,
        volume,
        muted,
        always_on_top: false,
        autoplay_next: true,
    }
}

fn format_time(ms: u64) -> String {
    let total_sec = ms / 1000;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

fn query_registry(key: &str, value_name: Option<&str>) -> Option<String> {
    let mut cmd = Command::new("reg.exe");
    cmd.arg("query").arg(key);
    if let Some(v) = value_name {
        cmd.arg("/v").arg(v);
    } else {
        cmd.arg("/ve");
    }

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = regex::Regex::new(r"REG_SZ\s+(.+)").ok()?;
    let cap = re.captures(&stdout)?;
    Some(cap[1].trim().to_string())
}

fn get_candidate_paths() -> Vec<String> {
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    let pf_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let localappdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let userprofile = std::env::var("USERPROFILE").unwrap_or_default();

    let mut paths = vec![
        format!(r"{}\K-Lite Codec Pack\MPC-HC64\mpc-hc64.exe", pf_x86),
        format!(r"{}\K-Lite Codec Pack\MPC-HC\mpc-hc.exe", pf_x86),
        format!(r"{}\K-Lite Codec Pack\MPC-HC64\mpc-hc64.exe", pf),
        format!(r"{}\K-Lite Codec Pack\MPC-HC\mpc-hc.exe", pf),
        format!(r"{}\K-Lite Codec Pack\MPC-BE64\mpc-be64.exe", pf_x86),
        format!(r"{}\K-Lite Codec Pack\MPC-BE64\mpc-be64.exe", pf),
        format!(r"{}\MPC-HC\mpc-hc64.exe", pf),
        format!(r"{}\MPC-HC\mpc-hc.exe", pf_x86),
        format!(r"{}\MPC-BE x64\mpc-be64.exe", pf),
        format!(r"{}\MPC-BE\mpc-be.exe", pf_x86),
        format!(r"{}\MPC-BE\mpc-be64.exe", pf),
    ];

    if !localappdata.is_empty() {
        paths.push(format!(r"{}\Programs\MPC-HC\mpc-hc64.exe", localappdata));
        paths.push(format!(r"{}\Programs\MPC-BE\mpc-be64.exe", localappdata));
    }

    if !userprofile.is_empty() {
        paths.push(format!(r"{}\scoop\apps\mpc-hc\current\mpc-hc64.exe", userprofile));
        paths.push(format!(r"{}\scoop\apps\mpc-be\current\mpc-be64.exe", userprofile));
        paths.push(format!(r"{}\scoop\shims\mpc-hc64.exe", userprofile));
        paths.push(format!(r"{}\scoop\shims\mpc-be64.exe", userprofile));
    }

    paths
}


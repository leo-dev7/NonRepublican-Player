use crate::models::{Attachment, Course, Lesson, Module};
use crate::services::storage::{chrono_like_now, StorageService};
use crate::utils::clean_titles::{clean_title, natural_sort_cmp};
use crate::utils::file_types::{
    get_attachment_kind, get_extension, get_file_prefix, is_ignored_directory,
    is_system_or_junk_file, is_video_file, is_subtitle_file,
};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

pub fn normalize_course_path(p: &str) -> String {
    let trimmed = p.trim().replace('\\', "/");
    trimmed.trim_end_matches('/').to_string()
}

pub fn compute_course_id(root_path: &str) -> String {
    let norm = normalize_course_path(root_path).to_lowercase();
    let mut hasher = Sha256::new();
    hasher.update(norm.as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    hex[..16].to_string()
}

pub fn compute_legacy_course_id(root_path: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(root_path.as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    hex[..16].to_string()
}

pub fn compute_slash_course_id(root_path: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(root_path.replace('\\', "/").as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    hex[..16].to_string()
}

pub fn make_id(relative_path: &str) -> String {
    let norm = normalize_course_path(relative_path).to_lowercase();
    let mut hasher = Sha256::new();
    hasher.update(norm.as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    hex[..16].to_string()
}

fn is_generic_lesson_name(name: &str) -> bool {
    let base = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name)
        .trim()
        .to_lowercase();
    matches!(
        base.as_str(),
        "video" | "aula" | "lesson" | "1" | "01" | "main" | "index" | "part1" | "part 1"
    )
}

struct ScannedFile {
    file_name: String,
    file_path: String,
    rel_path: String,
    extension: String,
    is_video: bool,
    is_subtitle: bool,
    is_attachment: bool,
}

struct ScannedDir {
    #[allow(dead_code)]
    dir_path: String,
    rel_dir: String,
    dir_name: String,
    files: Vec<ScannedFile>,
    sub_dirs: Vec<ScannedDir>,
}

struct CacheEntry {
    course: Course,
    mtime: SystemTime,
    hub_mtime: SystemTime,
    cached_at: Instant,
}

pub struct CourseScannerService {
    storage: Arc<StorageService>,
    cache: Arc<Mutex<HashMap<String, CacheEntry>>>,
}

impl CourseScannerService {
    pub fn new(storage: Arc<StorageService>) -> Self {
        Self {
            storage,
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn invalidate_cache(&self, root_path: Option<&str>) {
        let mut cache = self.cache.lock().unwrap();
        if let Some(root) = root_path {
            let key = normalize_course_path(root).to_lowercase();
            cache.remove(&key);
        } else {
            cache.clear();
        }
    }

    fn get_existing_notes_set(&self, course_root_path: &str) -> HashSet<String> {
        let notes_dir = Path::new(course_root_path).join(".course-hub").join("notes");
        let mut set = HashSet::new();
        if let Ok(entries) = fs::read_dir(notes_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".md") {
                    set.insert(name[..name.len() - 3].to_lowercase());
                }
            }
        }
        set
    }

    pub fn scan_folder(&self, root_path: &str, force: bool) -> Result<Course, String> {
        let cache_key = normalize_course_path(root_path).to_lowercase();
        let path = Path::new(root_path);
        let current_mtime = path
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let current_hub_mtime = path
            .join(".course-hub.json")
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        if !force {
            let cache = self.cache.lock().unwrap();
            if let Some(cached) = cache.get(&cache_key) {
                if cached.mtime == current_mtime
                    && cached.hub_mtime == current_hub_mtime
                    && cached.cached_at.elapsed() < Duration::from_secs(30)
                {
                    return Ok(cached.course.clone());
                }
            }
        }

        let root_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(root_path);
        let course_id = make_id(root_path);

        let hub = self.storage.load_course_hub(root_path);
        let progress_map = hub.as_ref().map(|h| &h.progress);
        let existing_notes = self.get_existing_notes_set(root_path);

        let root_node = self.scan_dir_node(path, path);

        let mut modules = Vec::new();

        if let Some(node) = root_node {
            if !node.sub_dirs.is_empty() {
                let mut sorted_subdirs = node.sub_dirs;
                sorted_subdirs.sort_by(|a, b| natural_sort_cmp(&a.dir_name, &b.dir_name));

                for (idx, sub_dir) in sorted_subdirs.into_iter().enumerate() {
                    let m = self.node_to_module(
                        sub_dir,
                        idx as i32,
                        progress_map,
                        root_path,
                        &existing_notes,
                    );
                    modules.push(m);
                }

                // If root folder has direct videos
                let root_videos: Vec<_> = node.files.iter().filter(|f| f.is_video).collect();
                if !root_videos.is_empty() {
                    let root_subs: Vec<_> = node.files.iter().filter(|f| f.is_subtitle).collect();
                    let root_atts: Vec<_> = node.files.iter().filter(|f| f.is_attachment).collect();

                    let root_lessons = self.build_lessons(
                        &root_videos,
                        &root_subs,
                        &root_atts,
                        ".",
                        "Aulas Iniciais",
                        progress_map,
                        &existing_notes,
                    );

                    let root_mod_atts = root_atts.iter().map(|att| self.file_to_attachment(att, None)).collect();
                    let root_duration: u64 = root_lessons.iter().map(|l| l.duration_ms).sum();
                    let root_completed = root_lessons.iter().filter(|l| l.is_completed).count();

                    let root_mod = Module {
                        id: make_id("."),
                        title: "Aulas Iniciais".to_string(),
                        clean_title: "Aulas Iniciais".to_string(),
                        relative_path: ".".to_string(),
                        order: -1,
                        lessons: root_lessons,
                        attachments: root_mod_atts,
                        sub_modules: None,
                        total_duration_ms: root_duration,
                        completed_lessons_count: root_completed,
                    };

                    modules.insert(0, root_mod);
                }
            } else if !node.files.is_empty() {
                let m = self.node_to_module(
                    node,
                    0,
                    progress_map,
                    root_path,
                    &existing_notes,
                );
                modules.push(m);
            }
        }

        let (total_lessons, completed_lessons, total_duration) = count_lessons_recursive(&modules);

        // Determine custom or effective course title (prioritizing custom/hub title)
        let effective_title = if let Some(ref h) = hub {
            if let Some(ref ct) = h.custom_title {
                if !ct.trim().is_empty() {
                    ct.trim().to_string()
                } else if !h.title.trim().is_empty() {
                    h.title.trim().to_string()
                } else {
                    clean_title(root_name)
                }
            } else if !h.title.trim().is_empty() {
                h.title.trim().to_string()
            } else {
                clean_title(root_name)
            }
        } else {
            let global_list = self.storage.get_course_list();
            let norm_key = root_path.trim().replace('\\', "/").to_lowercase();
            if let Some(entry) = global_list.iter().find(|c| {
                c.id == course_id || c.root_path.trim().replace('\\', "/").to_lowercase() == norm_key
            }) {
                entry.title.clone()
            } else {
                clean_title(root_name)
            }
        };

        let course = Course {
            id: course_id,
            title: effective_title.clone(),
            clean_title: effective_title,
            root_path: root_path.to_string(),
            created_at: chrono_like_now(),
            last_accessed_at: chrono_like_now(),
            last_lesson_id: hub.as_ref().and_then(|h| h.last_lesson_id.clone()),
            last_position_ms: hub.as_ref().and_then(|h| h.last_position_ms),
            total_duration_ms: total_duration,
            completed_lessons_count: completed_lessons,
            total_lessons_count: total_lessons,
            modules,
            attachments: Vec::new(),
            metadata: None,
        };

        let mut cache = self.cache.lock().unwrap();
        cache.insert(
            cache_key,
            CacheEntry {
                course: course.clone(),
                mtime: current_mtime,
                hub_mtime: current_hub_mtime,
                cached_at: Instant::now(),
            },
        );

        Ok(course)
    }

    fn scan_dir_node(&self, root_path: &Path, current_dir: &Path) -> Option<ScannedDir> {
        let rel_dir = pathdiff_relative(root_path, current_dir).unwrap_or_else(|| ".".to_string());
        let dir_name = current_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();

        let entries = fs::read_dir(current_dir).ok()?;
        let mut files = Vec::new();
        let mut sub_dirs = Vec::new();

        let mut sorted_entries = Vec::new();
        for entry in entries.flatten() {
            sorted_entries.push(entry);
        }
        sorted_entries.sort_by(|a, b| {
            natural_sort_cmp(
                &a.file_name().to_string_lossy(),
                &b.file_name().to_string_lossy(),
            )
        });

        for entry in sorted_entries {
            let file_type = match entry.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            let name = entry.file_name().to_string_lossy().to_string();

            if file_type.is_dir() {
                if is_ignored_directory(&name) {
                    continue;
                }
                let sub_path = entry.path();
                if let Some(sub_node) = self.scan_dir_node(root_path, &sub_path) {
                    if !sub_node.files.is_empty() || !sub_node.sub_dirs.is_empty() {
                        sub_dirs.push(sub_node);
                    }
                }
            } else if file_type.is_file() {
                if is_system_or_junk_file(&name) {
                    continue;
                }
                let file_path = entry.path();
                let rel_path = pathdiff_relative(root_path, &file_path).unwrap_or_default();
                let ext = get_extension(&file_path);
                let is_video = is_video_file(&file_path);
                let is_subtitle = is_subtitle_file(&file_path);
                let is_attachment = !is_video && !is_subtitle;

                files.push(ScannedFile {
                    file_name: name,
                    file_path: file_path.to_string_lossy().to_string(),
                    rel_path,
                    extension: ext,
                    is_video,
                    is_subtitle,
                    is_attachment,
                });
            }
        }

        Some(ScannedDir {
            dir_path: current_dir.to_string_lossy().to_string(),
            rel_dir,
            dir_name,
            files,
            sub_dirs,
        })
    }

    fn node_to_module(
        &self,
        node: ScannedDir,
        order: i32,
        progress_map: Option<&HashMap<String, crate::models::LessonProgressRecord>>,
        root_path: &str,
        existing_notes: &HashSet<String>,
    ) -> Module {
        let module_id = make_id(&node.rel_dir);
        let clean_dir_title = clean_title(&node.dir_name);

        let video_files: Vec<_> = node.files.iter().filter(|f| f.is_video).collect();
        let subtitle_files: Vec<_> = node.files.iter().filter(|f| f.is_subtitle).collect();
        let attachment_files: Vec<_> = node.files.iter().filter(|f| f.is_attachment).collect();

        let lessons = self.build_lessons(
            &video_files,
            &subtitle_files,
            &attachment_files,
            &node.rel_dir,
            &clean_dir_title,
            progress_map,
            existing_notes,
        );

        let module_attachments = attachment_files
            .iter()
            .map(|att| self.file_to_attachment(att, None))
            .collect();

        let mut sub_modules = Vec::new();
        if !node.sub_dirs.is_empty() {
            let mut sorted = node.sub_dirs;
            sorted.sort_by(|a, b| natural_sort_cmp(&a.dir_name, &b.dir_name));
            for (idx, sub) in sorted.into_iter().enumerate() {
                sub_modules.push(self.node_to_module(
                    sub,
                    idx as i32,
                    progress_map,
                    root_path,
                    existing_notes,
                ));
            }
        }

        let direct_duration: u64 = lessons.iter().map(|l| l.duration_ms).sum();
        let sub_duration: u64 = sub_modules.iter().map(|sm| sm.total_duration_ms).sum();

        let direct_completed = lessons.iter().filter(|l| l.is_completed).count();
        let sub_completed: usize = sub_modules.iter().map(|sm| sm.completed_lessons_count).sum();

        Module {
            id: module_id,
            title: node.dir_name,
            clean_title: clean_dir_title,
            relative_path: node.rel_dir,
            order,
            lessons,
            attachments: module_attachments,
            sub_modules: if sub_modules.is_empty() {
                None
            } else {
                Some(sub_modules)
            },
            total_duration_ms: direct_duration + sub_duration,
            completed_lessons_count: direct_completed + sub_completed,
        }
    }

    fn build_lessons(
        &self,
        video_files: &[&ScannedFile],
        subtitle_files: &[&ScannedFile],
        attachment_files: &[&ScannedFile],
        rel_dir: &str,
        folder_title: &str,
        progress_map: Option<&HashMap<String, crate::models::LessonProgressRecord>>,
        existing_notes: &HashSet<String>,
    ) -> Vec<Lesson> {
        let module_id = make_id(rel_dir);

        video_files
            .iter()
            .enumerate()
            .map(|(idx, video)| {
                let lesson_id = make_id(&video.rel_path);
                let mut display_title = clean_title(&video.file_name);
                if is_generic_lesson_name(&video.file_name) && rel_dir != "." {
                    display_title = folder_title.to_string();
                }

                let video_prefix = get_file_prefix(&video.file_name);
                let matching_sub = subtitle_files
                    .iter()
                    .find(|s| get_file_prefix(&s.file_name) == video_prefix)
                    .or_else(|| {
                        if subtitle_files.len() == 1 {
                            subtitle_files.first()
                        } else {
                            None
                        }
                    });

                let matching_atts: Vec<_> = attachment_files
                    .iter()
                    .filter(|att| {
                        if video_files.len() <= 1 {
                            return true;
                        }
                        !video_prefix.is_empty() && get_file_prefix(&att.file_name) == video_prefix
                    })
                    .map(|att| self.file_to_attachment(att, Some(&lesson_id)))
                    .collect();

                let slash_lesson_id = compute_slash_course_id(&video.rel_path);
                let legacy_lesson_id = compute_legacy_course_id(&video.rel_path);

                let prog = progress_map.and_then(|m| {
                    m.get(&lesson_id)
                        .or_else(|| m.get(&slash_lesson_id))
                        .or_else(|| m.get(&legacy_lesson_id))
                });

                let has_notes = existing_notes.contains(&lesson_id.to_lowercase())
                    || existing_notes.contains(&slash_lesson_id.to_lowercase())
                    || existing_notes.contains(&legacy_lesson_id.to_lowercase());

                Lesson {
                    id: lesson_id,
                    module_id: module_id.clone(),
                    original_filename: video.file_name.clone(),
                    clean_title: display_title,
                    relative_path: video.rel_path.clone(),
                    absolute_path: video.file_path.clone(),
                    extension: video.extension.clone(),
                    order: idx,
                    duration_ms: prog.map(|p| p.duration_ms).unwrap_or(0),
                    last_position_ms: prog.map(|p| p.last_position_ms).unwrap_or(0),
                    is_completed: prog.map(|p| p.is_completed).unwrap_or(false),
                    completed_at: prog.and_then(|p| p.completed_at.clone()),
                    subtitle_path: matching_sub.map(|s| s.file_path.clone()),
                    attachments: matching_atts,
                    has_notes,
                }
            })
            .collect()
    }

    fn file_to_attachment(&self, file: &ScannedFile, lesson_id: Option<&str>) -> Attachment {
        let size = fs::metadata(&file.file_path).map(|m| m.len()).unwrap_or(0);
        Attachment {
            id: make_id(&file.rel_path),
            lesson_id: lesson_id.map(|s| s.to_string()),
            filename: file.file_name.clone(),
            clean_title: clean_title(&file.file_name),
            relative_path: file.rel_path.clone(),
            absolute_path: file.file_path.clone(),
            extension: file.extension.clone(),
            kind: get_attachment_kind(&file.extension),
            size_bytes: size,
        }
    }
}

fn count_lessons_recursive(modules: &[Module]) -> (usize, usize, u64) {
    let mut total = 0;
    let mut completed = 0;
    let mut duration = 0;
    for m in modules {
        total += m.lessons.len();
        completed += m.lessons.iter().filter(|l| l.is_completed).count();
        duration += m.lessons.iter().map(|l| l.duration_ms).sum::<u64>();
        if let Some(ref subs) = m.sub_modules {
            let (sub_tot, sub_comp, sub_dur) = count_lessons_recursive(subs);
            total += sub_tot;
            completed += sub_comp;
            duration += sub_dur;
        }
    }
    (total, completed, duration)
}

fn pathdiff_relative(base: &Path, target: &Path) -> Option<String> {
    let base_canonical = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    let target_canonical = target.canonicalize().unwrap_or_else(|_| target.to_path_buf());

    if let Ok(rel) = target_canonical.strip_prefix(&base_canonical) {
        let s = rel.to_string_lossy().replace('\\', "/");
        if s.is_empty() {
            Some(".".to_string())
        } else {
            Some(s)
        }
    } else {
        // Fallback for non-canonical
        let b = base.to_string_lossy().replace('\\', "/");
        let t = target.to_string_lossy().replace('\\', "/");
        if t.starts_with(&b) {
            let mut rem = t[b.len()..].trim_start_matches('/').to_string();
            if rem.is_empty() {
                rem = ".".to_string();
            }
            Some(rem)
        } else {
            Some(t)
        }
    }
}


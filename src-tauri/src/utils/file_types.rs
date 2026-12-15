use crate::models::AttachmentKind;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

static VIDEO_EXTENSIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "mp4", "mkv", "avi", "webm", "mov", "wmv", "flv", "m4v", "ts", "mpg", "mpeg",
    ]
    .into_iter()
    .collect()
});

static SUBTITLE_EXTENSIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    ["srt", "vtt", "ass", "ssa", "sub", "idx"]
        .into_iter()
        .collect()
});

static CODE_EXTENSIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "js", "ts", "jsx", "tsx", "vue", "py", "java", "c", "cpp", "h", "hpp", "cs", "rb", "go",
        "rs", "php", "swift", "kt", "scala", "sh", "bash", "zsh", "ps1", "bat", "cmd", "sql",
        "html", "htm", "css", "scss", "sass", "less", "json", "xml", "yaml", "yml", "toml", "ini",
    ]
    .into_iter()
    .collect()
});

static DOCUMENT_EXTENSIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    ["pdf", "txt", "md", "markdown", "doc", "docx", "epub"]
        .into_iter()
        .collect()
});

static ARCHIVE_EXTENSIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    ["zip", "rar", "7z", "tar", "gz", "bz2", "xz"]
        .into_iter()
        .collect()
});

static IGNORED_SYSTEM_FILES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "desktop.ini",
        "thumbs.db",
        "ehthumbs.db",
        "ehthumbs_vista.db",
        ".ds_store",
        "autorun.inf",
        "folder.ico",
        "icon\r",
    ]
    .into_iter()
    .collect()
});

static IGNORED_DIRECTORIES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "node_modules",
        "$recycle.bin",
        "system volume information",
        ".course-hub",
        ".git",
        ".idea",
        ".vscode",
        ".gemini",
        ".antigravity",
    ]
    .into_iter()
    .collect()
});

pub fn get_extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default()
}

pub fn is_video_file(path: &Path) -> bool {
    let ext = get_extension(path);
    VIDEO_EXTENSIONS.contains(ext.as_str())
}

pub fn is_subtitle_file(path: &Path) -> bool {
    let ext = get_extension(path);
    SUBTITLE_EXTENSIONS.contains(ext.as_str())
}

pub fn get_file_prefix(filename: &str) -> String {
    let path = Path::new(filename);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(filename);
    stem.to_string()
}

pub fn is_system_or_junk_file(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    if lower.starts_with('.') {
        return true;
    }
    if IGNORED_SYSTEM_FILES.contains(lower.as_str()) {
        return true;
    }
    if lower.ends_with(".tmp") || lower.ends_with(".crdownload") || lower.ends_with(".part") {
        return true;
    }
    if lower.ends_with(".lnk") || lower.ends_with(".url") {
        return true;
    }
    false
}

pub fn is_ignored_directory(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    if lower.starts_with('.') {
        return true;
    }
    if IGNORED_DIRECTORIES.contains(lower.as_str()) {
        return true;
    }
    false
}

pub fn get_attachment_kind(ext: &str) -> AttachmentKind {
    let lower = ext.trim().trim_start_matches('.').to_lowercase();
    if lower == "pdf" {
        AttachmentKind::Pdf
    } else if CODE_EXTENSIONS.contains(lower.as_str()) {
        AttachmentKind::Code
    } else if ARCHIVE_EXTENSIONS.contains(lower.as_str()) {
        AttachmentKind::Archive
    } else if DOCUMENT_EXTENSIONS.contains(lower.as_str()) {
        AttachmentKind::Text
    } else {
        AttachmentKind::Other
    }
}


use regex::Regex;
use std::cmp::Ordering;
use std::sync::LazyLock;

static BRACKET_TAG_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s*[\[\(]\s*(?:1080p|720p|480p|360p|2160p|4K|HDR|Dual[- ]?Audio|WEB[- ]?DL|WEB[- ]?Rip|BRRip|BluRay|BDRip|DVDRip|HDTV|HEVC|x264|x265|H\.?264|H\.?265|AAC|AC3|DTS|10bit|Hi10P|FLAC|5\.1|AMZN|NF|REPACK|PROPER|SDH|CC|ENG|www\..+?|FreeCourseWeb\.com|DownloadFreeCourse\.com|\.com|\.net|\.org)[^\]\)]*[\]\)]").unwrap()
});

static EXTENSION_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.[a-z0-9]{2,5}$").unwrap()
});

static EXTRA_WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s{2,}").unwrap()
});

static TRAILING_DASH_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\s\-_]+$").unwrap()
});

static LEADING_DASH_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[\s\-_]+").unwrap()
});

static DOT_BETWEEN_LETTERS_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"([a-zA-Z])\.([a-zA-Z])").unwrap()
});

pub fn clean_title(filename: &str) -> String {
    let mut name = filename.to_string();

    // Remove file extension
    name = EXTENSION_REGEX.replace(&name, "").to_string();

    // Remove bracket/parenthesis tags
    name = BRACKET_TAG_REGEX.replace_all(&name, "").to_string();

    // Replace underscores with spaces
    name = name.replace('_', " ");

    // Replace dots between letters with spaces: e.g. "foo.bar" -> "foo bar"
    name = DOT_BETWEEN_LETTERS_REGEX.replace_all(&name, "$1 $2").to_string();

    // Clean up whitespace and dashes
    name = EXTRA_WHITESPACE_REGEX.replace_all(&name, " ").to_string();
    name = TRAILING_DASH_REGEX.replace(&name, "").to_string();
    name = LEADING_DASH_REGEX.replace(&name, "").to_string();
    let trimmed = name.trim().to_string();

    if trimmed.is_empty() {
        filename.to_string()
    } else {
        trimmed
    }
}

/// Natural sort comparator (handles numbers naturally: "2" < "10")
pub fn natural_sort_cmp(a: &str, b: &str) -> Ordering {
    let mut a_chars = a.chars().peekable();
    let mut b_chars = b.chars().peekable();

    while let (Some(&ca), Some(&cb)) = (a_chars.peek(), b_chars.peek()) {
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let mut na = 0u64;
            while let Some(&c) = a_chars.peek() {
                if c.is_ascii_digit() {
                    na = na.saturating_mul(10).saturating_add(c.to_digit(10).unwrap() as u64);
                    a_chars.next();
                } else {
                    break;
                }
            }

            let mut nb = 0u64;
            while let Some(&c) = b_chars.peek() {
                if c.is_ascii_digit() {
                    nb = nb.saturating_mul(10).saturating_add(c.to_digit(10).unwrap() as u64);
                    b_chars.next();
                } else {
                    break;
                }
            }

            match na.cmp(&nb) {
                Ordering::Equal => continue,
                other => return other,
            }
        } else {
            let la = ca.to_ascii_lowercase();
            let lb = cb.to_ascii_lowercase();
            match la.cmp(&lb) {
                Ordering::Equal => {
                    a_chars.next();
                    b_chars.next();
                }
                other => return other,
            }
        }
    }

    a.len().cmp(&b.len())
}


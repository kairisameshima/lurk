use std::collections::HashMap;
use std::path::{Path, PathBuf};

use color_eyre::Result;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BookFormat {
    Pdf,
    Epub,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BookEntry {
    pub filename: String,
    pub path: PathBuf,
    pub title: String,
    pub format: BookFormat,
}

#[derive(Debug, Clone)]
pub struct Chapter {
    pub title: String,
    pub paragraph_idx: usize,
}

#[derive(Debug, Clone)]
pub struct BookContent {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub chapters: Vec<Chapter>,
}

pub fn scan_library(dirs: &[&str]) -> Vec<BookEntry> {
    let mut books: Vec<BookEntry> = Vec::new();
    for dir in dirs {
        scan_dir_recursive(Path::new(dir), &mut books);
    }
    books.sort_by(|a, b| a.title.cmp(&b.title));
    books
}

fn scan_dir_recursive(dir: &Path, books: &mut Vec<BookEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            scan_dir_recursive(&path, books);
            continue;
        }
        let Some(ext) = path.extension().map(|e| e.to_string_lossy().to_lowercase()) else {
            continue;
        };
        let format = match ext.as_str() {
            "pdf" => BookFormat::Pdf,
            "epub" => BookFormat::Epub,
            _ => continue,
        };
        let filename = entry.file_name().to_string_lossy().to_string();
        let title = filename
            .rsplit_once('.')
            .map(|(name, _)| name)
            .unwrap_or(&filename)
            .replace('_', " ")
            .replace('-', " ");
        books.push(BookEntry {
            filename,
            path,
            title,
            format,
        });
    }
}

pub fn extract_book(path: &Path) -> Result<BookContent> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "epub" => extract_epub(path),
        _ => extract_pdf(path),
    }
}

fn title_from_path(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Unknown".to_string())
        .replace('_', " ")
        .replace('-', " ")
}

fn paragraphs_from_text(raw: &str) -> Vec<String> {
    // Split on blank lines rather than the literal "\n\n" — EPUB sources often
    // use \r\n line endings and indentation whitespace between block tags,
    // which would otherwise merge whole chapters into one paragraph.
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                paragraphs.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(trimmed);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current.join(" "));
    }
    paragraphs
}

fn extract_pdf(path: &Path) -> Result<BookContent> {
    let title = title_from_path(path);
    let raw = pdf_extract::extract_text(path)
        .map_err(|e| color_eyre::eyre::eyre!("PDF extraction failed: {e}"))?;
    let paragraphs = paragraphs_from_text(&raw);
    if paragraphs.is_empty() {
        return Err(color_eyre::eyre::eyre!(
            "no readable text found — this PDF may be scanned/image-based"
        ));
    }
    let chapters = detect_chapters(&paragraphs);
    Ok(BookContent { title, paragraphs, chapters })
}

fn extract_epub(path: &Path) -> Result<BookContent> {
    let title = title_from_path(path);
    let mut doc = epub::doc::EpubDoc::new(path)
        .map_err(|e| color_eyre::eyre::eyre!("EPUB open failed: {e}"))?;

    let mut all_text = String::new();
    while doc.go_next() {
        if let Some((content, _mime)) = doc.get_current_str() {
            let plain = strip_html(&content);
            if !plain.trim().is_empty() {
                all_text.push_str(&plain);
                all_text.push_str("\n\n");
            }
        }
    }

    let paragraphs = paragraphs_from_text(&all_text);
    let chapters = detect_chapters(&paragraphs);
    Ok(BookContent { title, paragraphs, chapters })
}

fn strip_html(html: &str) -> String {
    use std::sync::LazyLock;
    use regex::Regex;

    static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)</?(p|div|br|h[1-6]|li|tr|blockquote)[^>]*>").unwrap()
    });
    static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
    static NEWLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());

    let text = BLOCK_RE.replace_all(html, "\n");
    let text = TAG_RE.replace_all(&text, "");

    let text = text
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&mdash;", "\u{2014}")
        .replace("&ndash;", "\u{2013}")
        .replace("&hellip;", "\u{2026}")
        .replace("&rsquo;", "\u{2019}")
        .replace("&lsquo;", "\u{2018}")
        .replace("&rdquo;", "\u{201D}")
        .replace("&ldquo;", "\u{201C}");

    NEWLINE_RE.replace_all(&text, "\n\n").to_string()
}

fn progress_path() -> PathBuf {
    PathBuf::from(".reading-progress.json")
}

fn load_progress() -> HashMap<String, usize> {
    let Ok(data) = std::fs::read_to_string(progress_path()) else {
        return HashMap::new();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_progress(filename: &str, line_offset: usize) {
    let mut progress = load_progress();
    progress.insert(filename.to_string(), line_offset);
    if let Ok(json) = serde_json::to_string_pretty(&progress) {
        let _ = std::fs::write(progress_path(), json);
    }
}

pub fn get_progress(filename: &str) -> Option<usize> {
    let progress = load_progress();
    progress.get(filename).copied()
}

/// Detect chapter headings from extracted paragraphs
fn detect_chapters(paragraphs: &[String]) -> Vec<Chapter> {
    use regex::Regex;

    let chapter_re = Regex::new(r"(?i)^chapter\s+(\d+|[ivxlc]+)[\s:.·\-–—]*(.*)").unwrap();
    let part_re = Regex::new(r"(?i)^part\s+(\d+|[ivxlc]+)[\s:.·\-–—]*(.*)").unwrap();
    let numbered_re = Regex::new(r"^(\d{1,3})[\s:.·\-–—]+\s*([A-Z].{2,})").unwrap();

    let mut chapters = Vec::new();

    for (idx, para) in paragraphs.iter().enumerate() {
        let trimmed = para.trim();

        // Skip very long paragraphs — headings are short
        if trimmed.len() > 120 {
            continue;
        }

        if let Some(caps) = chapter_re.captures(trimmed) {
            let num = &caps[1];
            let rest = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");
            let title = if rest.is_empty() {
                format!("Chapter {num}")
            } else {
                format!("Chapter {num}: {rest}")
            };
            chapters.push(Chapter {
                title,
                paragraph_idx: idx,
            });
        } else if let Some(caps) = part_re.captures(trimmed) {
            let num = &caps[1];
            let rest = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");
            let title = if rest.is_empty() {
                format!("Part {num}")
            } else {
                format!("Part {num}: {rest}")
            };
            chapters.push(Chapter {
                title,
                paragraph_idx: idx,
            });
        } else if let Some(caps) = numbered_re.captures(trimmed) {
            let num = &caps[1];
            let rest = caps[2].trim();
            // Only if it looks like a heading (not too long, mostly title case or caps)
            if rest.len() < 80 {
                chapters.push(Chapter {
                    title: format!("{num}. {rest}"),
                    paragraph_idx: idx,
                });
            }
        } else if trimmed.len() >= 3
            && trimmed.len() <= 60
            && trimmed == trimmed.to_uppercase()
            && trimmed.chars().any(|c| c.is_alphabetic())
            && !trimmed.starts_with('#')
            && !trimmed.starts_with("//")
            && !trimmed.contains('(')
        {
            // ALL CAPS short lines are likely section headers
            chapters.push(Chapter {
                title: titlecase_from_upper(trimmed),
                paragraph_idx: idx,
            });
        }
    }

    // If no chapters detected, don't return empty — give at least "Beginning"
    if chapters.is_empty() {
        chapters.push(Chapter {
            title: "Beginning".to_string(),
            paragraph_idx: 0,
        });
    }

    chapters
}

/// Convert "ALL CAPS TITLE" to "All Caps Title"
fn titlecase_from_upper(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    let rest: String = chars.collect::<String>().to_lowercase();
                    format!("{}{rest}", first.to_uppercase())
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

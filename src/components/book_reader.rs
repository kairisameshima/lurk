use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
};

use crate::action::Action;
use crate::config::*;
use crate::glossary::{Glossary, GlossaryMatch};
use crate::pdf::BookContent;

use super::Component;

const MODULES: &[&str] = &[
    "core", "engine", "handler", "service", "utils", "config", "pipeline", "middleware",
];
const FILES: &[&str] = &[
    "processor.rs",
    "manager.rs",
    "builder.rs",
    "context.rs",
    "resolver.rs",
    "validator.rs",
    "transform.rs",
    "dispatch.rs",
];
const WARNINGS: &[&str] = &[
    "unused variable",
    "unreachable pattern",
    "unused import",
    "dead code",
    "unused mut",
    "unused assignment",
    "unreachable code",
    "redundant clone",
];
const VAR_NAMES: &[&str] = &[
    "ctx", "buf", "res", "idx", "tmp", "val", "key", "out", "cfg", "msg", "ptr", "len",
];
const NOTES: &[&str] = &[
    "`#[warn(unused_variables)]` on by default",
    "`#[warn(dead_code)]` on by default",
    "`#[warn(unused_imports)]` on by default",
    "`#[warn(unreachable_patterns)]` on by default",
    "`#[warn(unused_mut)]` on by default",
    "`#[warn(unused_assignments)]` on by default",
];

fn deterministic_hash(idx: usize) -> usize {
    // Simple deterministic hash from paragraph index
    let mut h = idx.wrapping_mul(2654435761);
    h ^= h >> 16;
    h = h.wrapping_mul(0x45d9f3b);
    h ^= h >> 16;
    h
}

pub struct BookReader {
    pub content: Option<BookContent>,
    pub line_offset: usize,
    pub loading: bool,
    pub error: Option<String>,
    pub current_filename: Option<String>,
    cached_lines: Vec<Vec<(String, WarningLineKind)>>,
    cached_width: usize,
    /// Maps paragraph index → starting line index in cached_lines
    paragraph_line_offsets: Vec<usize>,
    /// Chapter list overlay state
    pub chapter_list_visible: bool,
    pub chapter_list_selected: usize,
    /// Glossary annotation state
    pub annotations_visible: bool,
    glossary: Glossary,
}

#[derive(Clone)]
enum WarningLineKind {
    Compiling,
    WarningHeader,
    FilePath,
    Pipe,
    CodeLine,
    NoteLine,
    Blank,
}

impl BookReader {
    pub fn new() -> Self {
        Self {
            content: None,
            line_offset: 0,
            loading: false,
            error: None,
            current_filename: None,
            cached_lines: Vec::new(),
            cached_width: 0,
            paragraph_line_offsets: Vec::new(),
            chapter_list_visible: false,
            chapter_list_selected: 0,
            annotations_visible: false,
            glossary: Glossary::new(),
        }
    }

    fn invalidate_cache(&mut self) {
        self.cached_lines.clear();
        self.cached_width = 0;
        self.paragraph_line_offsets.clear();
    }

    pub fn open_loading(&mut self, filename: String) {
        self.current_filename = Some(filename);
        self.content = None;
        self.line_offset = 0;
        self.loading = true;
        self.error = None;
        self.invalidate_cache();
        self.chapter_list_visible = false;
        self.chapter_list_selected = 0;
    }

    pub fn set_content(&mut self, content: BookContent) {
        self.content = Some(content);
        self.loading = false;
        self.error = None;
        self.invalidate_cache();
    }

    pub fn restore_offset(&mut self, offset: usize) {
        self.line_offset = offset;
    }

    pub fn set_error(&mut self, err: String) {
        self.error = Some(err);
        self.loading = false;
    }

    fn build_cache(&mut self, width: usize) {
        if self.cached_width == width && !self.cached_lines.is_empty() {
            return;
        }

        let Some(content) = &self.content else {
            return;
        };

        let mut all_lines: Vec<(String, WarningLineKind)> = Vec::new();
        let mut para_offsets: Vec<usize> = Vec::new();
        let text_width = width.saturating_sub(12).max(20);

        // Initial "Compiling" line
        all_lines.push((
            format!("   Compiling {} v0.1.0", content.title.to_lowercase().replace(' ', "-")),
            WarningLineKind::Compiling,
        ));
        all_lines.push((String::new(), WarningLineKind::Blank));

        for (para_idx, paragraph) in content.paragraphs.iter().enumerate() {
            // Record line offset for this paragraph
            para_offsets.push(all_lines.len());
            let h = deterministic_hash(para_idx);
            let module = MODULES[h % MODULES.len()];
            let file = FILES[(h / MODULES.len()) % FILES.len()];
            let warning_type = WARNINGS[(h / (MODULES.len() * FILES.len())) % WARNINGS.len()];
            let var_name = VAR_NAMES[(h / 100) % VAR_NAMES.len()];
            let line_num = 50 + (h % 400);
            let note = NOTES[(h / 1000) % NOTES.len()];

            // Intermittent "Compiling" lines between warnings (every 3-5 paragraphs)
            if para_idx > 0 && para_idx % (3 + (h % 3)) == 0 {
                let crate_h = deterministic_hash(para_idx + 10000);
                let fake_crate = format!(
                    "{}-{}",
                    MODULES[crate_h % MODULES.len()],
                    FILES[(crate_h / 8) % FILES.len()].trim_end_matches(".rs")
                );
                let ver = format!(
                    "{}.{}.{}",
                    crate_h % 2,
                    (crate_h / 2) % 15,
                    (crate_h / 30) % 10
                );
                all_lines.push((
                    format!("   Compiling {fake_crate} v{ver}"),
                    WarningLineKind::Compiling,
                ));
            }

            // Warning header
            all_lines.push((
                format!("warning: {warning_type} `{var_name}`"),
                WarningLineKind::WarningHeader,
            ));

            // File path line
            all_lines.push((
                format!("  --> src/{module}/{file}:{line_num}:9"),
                WarningLineKind::FilePath,
            ));

            // Pipe separator
            all_lines.push(("   |".to_string(), WarningLineKind::Pipe));

            // Wrap paragraph text and render as code lines
            let wrapped = textwrap::wrap(paragraph, text_width);
            for (i, wl) in wrapped.iter().enumerate() {
                let ln = line_num + i;
                all_lines.push((
                    format!("{ln:>4} |     {wl}"),
                    WarningLineKind::CodeLine,
                ));
            }

            // Closing pipe
            all_lines.push(("   |".to_string(), WarningLineKind::Pipe));

            // Note line
            all_lines.push((
                format!("   = note: {note}"),
                WarningLineKind::NoteLine,
            ));

            // Blank separator
            all_lines.push((String::new(), WarningLineKind::Blank));
        }

        // Summary line at the end
        let warning_count = content.paragraphs.len();
        all_lines.push((
            format!(
                "warning: `{}` (lib) generated {warning_count} warnings",
                content.title.to_lowercase().replace(' ', "-")
            ),
            WarningLineKind::WarningHeader,
        ));
        all_lines.push((
            format!("    Finished `dev` profile [unoptimized + debuginfo] target(s)"),
            WarningLineKind::Compiling,
        ));

        self.cached_lines = all_lines
            .into_iter()
            .map(|(text, kind)| vec![(text, kind)])
            .collect();
        self.cached_width = width;
        self.paragraph_line_offsets = para_offsets;
    }

    fn total_lines(&self) -> usize {
        self.cached_lines.len()
    }

    /// Get the line offset for a given paragraph index
    fn line_for_paragraph(&self, para_idx: usize) -> usize {
        self.paragraph_line_offsets
            .get(para_idx)
            .copied()
            .unwrap_or(0)
    }

    /// Get the current chapter index based on line_offset
    pub fn current_chapter_index(&self) -> Option<usize> {
        let content = self.content.as_ref()?;
        if content.chapters.is_empty() {
            return None;
        }

        let mut current = 0;
        for (i, ch) in content.chapters.iter().enumerate() {
            let ch_line = self.line_for_paragraph(ch.paragraph_idx);
            if ch_line <= self.line_offset {
                current = i;
            } else {
                break;
            }
        }
        Some(current)
    }

    /// Get the current chapter title
    pub fn current_chapter_title(&self) -> Option<&str> {
        let idx = self.current_chapter_index()?;
        self.content
            .as_ref()?
            .chapters
            .get(idx)
            .map(|c| c.title.as_str())
    }

    /// Jump to a chapter by index
    pub fn go_to_chapter(&mut self, chapter_idx: usize) {
        if let Some(content) = &self.content {
            if let Some(ch) = content.chapters.get(chapter_idx) {
                self.line_offset = self.line_for_paragraph(ch.paragraph_idx);
            }
        }
        self.chapter_list_visible = false;
    }

    pub fn toggle_chapter_list(&mut self) {
        self.chapter_list_visible = !self.chapter_list_visible;
        if self.chapter_list_visible {
            // Pre-select current chapter
            if let Some(idx) = self.current_chapter_index() {
                self.chapter_list_selected = idx;
            }
        }
    }

    pub fn chapter_count(&self) -> usize {
        self.content
            .as_ref()
            .map(|c| c.chapters.len())
            .unwrap_or(0)
    }

    fn render_annotations(&self, frame: &mut Frame, area: Rect, matches: &[GlossaryMatch]) {
        let unique = Glossary::unique_terms(matches);

        let block = Block::default()
            .borders(Borders::LEFT)
            .border_style(Style::default().fg(COLOR_ANNOTATION_BORDER))
            .padding(Padding::new(1, 1, 0, 0))
            .title(" = note: glossary ")
            .title_style(Style::default().fg(COLOR_ANNOTATION_BORDER));

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let mut lines: Vec<Line> = Vec::new();

        if unique.is_empty() {
            lines.push(Line::from(Span::styled(
                "No annotated terms on screen.",
                Style::default().fg(COLOR_META),
            )));
        } else {
            for (name, definition, category) in &unique {
                // Term name in glossary color
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("[{}] ", category.label()),
                        Style::default().fg(COLOR_CATEGORY),
                    ),
                    Span::styled(
                        *name,
                        Style::default()
                            .fg(COLOR_GLOSSARY)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]));

                // Definition wrapped to panel width
                let def_width = inner.width.saturating_sub(2) as usize;
                let wrapped = textwrap::wrap(definition, def_width.max(10));
                for line in wrapped {
                    lines.push(Line::from(Span::styled(
                        format!("  {line}"),
                        Style::default().fg(ratatui::style::Color::White),
                    )));
                }

                // Blank separator
                lines.push(Line::default());
            }
        }

        let p = Paragraph::new(lines);
        frame.render_widget(p, inner);
    }

    fn render_chapter_list(&self, frame: &mut Frame, area: Rect) {
        use ratatui::layout::{Constraint, Flex, Layout};
        use ratatui::widgets::{Block, Borders, Clear, Padding};

        let content = match &self.content {
            Some(c) => c,
            None => return,
        };

        if content.chapters.is_empty() {
            return;
        }

        let popup_width = 60u16.min(area.width.saturating_sub(4));
        let popup_height =
            (content.chapters.len() as u16 + 4).min(area.height.saturating_sub(4));

        let [popup_area] = Layout::horizontal([Constraint::Length(popup_width)])
            .flex(Flex::Center)
            .areas(area);
        let [popup_area] = Layout::vertical([Constraint::Length(popup_height)])
            .flex(Flex::Center)
            .areas(popup_area);

        frame.render_widget(Clear, popup_area);

        let mut lines: Vec<Line> = vec![
            Line::from(Span::styled(
                " Chapters (Table of Contents)",
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::default(),
        ];

        let current_ch = self.current_chapter_index().unwrap_or(0);

        for (i, ch) in content.chapters.iter().enumerate() {
            let is_selected = i == self.chapter_list_selected;
            let is_current = i == current_ch;

            let marker = if is_current { "▸ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .bg(COLOR_SELECTED_BG)
                    .fg(ratatui::style::Color::White)
                    .add_modifier(Modifier::BOLD)
            } else if is_current {
                Style::default()
                    .fg(COLOR_ACCENT)
            } else {
                Style::default().fg(COLOR_META)
            };

            lines.push(Line::from(Span::styled(
                format!(" {marker}{}", ch.title),
                style,
            )));
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(COLOR_ACCENT))
            .padding(Padding::new(1, 1, 0, 0))
            .title(" c Chapters ")
            .title_style(Style::default().fg(COLOR_ACCENT));

        let p = Paragraph::new(lines).block(block);
        frame.render_widget(p, popup_area);
    }
}

impl Component for BookReader {
    fn handle_action(&mut self, action: &Action) -> Option<Action> {
        // If chapter list is visible, handle navigation within it
        if self.chapter_list_visible {
            match action {
                Action::NextItem | Action::ScrollDown(_) => {
                    let count = self.chapter_count();
                    if count > 0 && self.chapter_list_selected < count - 1 {
                        self.chapter_list_selected += 1;
                    }
                    return None;
                }
                Action::PrevItem | Action::ScrollUp(_) => {
                    self.chapter_list_selected =
                        self.chapter_list_selected.saturating_sub(1);
                    return None;
                }
                Action::ToggleChapterList => {
                    self.chapter_list_visible = false;
                    return None;
                }
                Action::GoToChapter(idx) => {
                    self.go_to_chapter(*idx);
                    return None;
                }
                _ => return None,
            }
        }

        match action {
            Action::NextItem | Action::ScrollDown(1) => {
                let total = self.total_lines();
                if total > 0 {
                    self.line_offset = (self.line_offset + 1).min(total.saturating_sub(1));
                }
                None
            }
            Action::PrevItem | Action::ScrollUp(1) => {
                self.line_offset = self.line_offset.saturating_sub(1);
                None
            }
            Action::ScrollUp(n) => {
                self.line_offset = self.line_offset.saturating_sub(*n as usize);
                None
            }
            Action::ScrollDown(n) => {
                let total = self.total_lines();
                if total > 0 {
                    self.line_offset =
                        (self.line_offset + *n as usize).min(total.saturating_sub(1));
                }
                None
            }
            Action::ToggleChapterList => {
                self.toggle_chapter_list();
                None
            }
            Action::GoToChapter(idx) => {
                self.go_to_chapter(*idx);
                None
            }
            Action::ToggleAnnotations => {
                self.annotations_visible = !self.annotations_visible;
                self.invalidate_cache();
                None
            }
            _ => None,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        if self.loading {
            let spinner_chars = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
            let idx =
                (chrono::Utc::now().timestamp_millis() / 100) as usize % spinner_chars.len();
            let lines = vec![
                Line::from(Span::styled(
                    format!("   {} Compiling ...", spinner_chars[idx]),
                    Style::default().fg(COLOR_COMPILING),
                )),
            ];
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if let Some(err) = &self.error {
            let lines = vec![Line::from(Span::styled(
                format!("error[E0433]: {err}"),
                Style::default().fg(ratatui::style::Color::Red),
            ))];
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if self.content.is_none() {
            return;
        }

        // Split area if annotations panel is visible
        let (text_area, annotation_area) = if self.annotations_visible {
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(68), Constraint::Percentage(32)])
                .split(area);
            (chunks[0], Some(chunks[1]))
        } else {
            (area, None)
        };

        let width = text_area.width as usize;
        self.build_cache(width);

        let visible_height = text_area.height as usize;
        let mut lines: Vec<Line> = Vec::new();
        let mut all_visible_matches: Vec<GlossaryMatch> = Vec::new();

        for line_group in self
            .cached_lines
            .iter()
            .skip(self.line_offset)
            .take(visible_height)
        {
            for (text, kind) in line_group {
                let line = match kind {
                    WarningLineKind::Compiling => Line::from(Span::styled(
                        text.as_str(),
                        Style::default()
                            .fg(COLOR_COMPILING)
                            .add_modifier(Modifier::BOLD),
                    )),
                    WarningLineKind::WarningHeader => Line::from(Span::styled(
                        text.as_str(),
                        Style::default()
                            .fg(COLOR_WARNING)
                            .add_modifier(Modifier::BOLD),
                    )),
                    WarningLineKind::FilePath => Line::from(Span::styled(
                        text.as_str(),
                        Style::default().fg(COLOR_FILEPATH),
                    )),
                    WarningLineKind::Pipe => Line::from(Span::styled(
                        text.as_str(),
                        Style::default().fg(COLOR_PIPE),
                    )),
                    WarningLineKind::CodeLine => {
                        if let Some(pipe_pos) = text.find('|') {
                            let (num_part, rest) = text.split_at(pipe_pos);
                            let pipe = &rest[..1];
                            let code_text = &rest[1..];

                            let matches = self.glossary.find_matches(code_text);
                            if self.annotations_visible {
                                all_visible_matches.extend_from_slice(&matches);
                            }

                            let mut spans = vec![
                                Span::styled(num_part, Style::default().fg(COLOR_LINENUMBER)),
                                Span::styled(pipe, Style::default().fg(COLOR_PIPE)),
                            ];

                            if matches.is_empty() {
                                spans.push(Span::styled(
                                    code_text,
                                    Style::default().fg(ratatui::style::Color::White),
                                ));
                            } else {
                                // Build spans with highlighted terms
                                let mut pos = 0;
                                for m in &matches {
                                    if m.start > pos {
                                        spans.push(Span::styled(
                                            &code_text[pos..m.start],
                                            Style::default().fg(ratatui::style::Color::White),
                                        ));
                                    }
                                    spans.push(Span::styled(
                                        &code_text[m.start..m.end],
                                        Style::default()
                                            .fg(COLOR_GLOSSARY)
                                            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                                    ));
                                    pos = m.end;
                                }
                                if pos < code_text.len() {
                                    spans.push(Span::styled(
                                        &code_text[pos..],
                                        Style::default().fg(ratatui::style::Color::White),
                                    ));
                                }
                            }
                            Line::from(spans)
                        } else {
                            Line::from(Span::styled(
                                text.as_str(),
                                Style::default().fg(ratatui::style::Color::White),
                            ))
                        }
                    }
                    WarningLineKind::NoteLine => Line::from(Span::styled(
                        text.as_str(),
                        Style::default().fg(COLOR_NOTE),
                    )),
                    WarningLineKind::Blank => Line::default(),
                };
                lines.push(line);
            }
        }

        let p = Paragraph::new(lines);
        frame.render_widget(p, text_area);

        // Render annotation panel
        if let Some(ann_area) = annotation_area {
            self.render_annotations(frame, ann_area, &all_visible_matches);
        }

        // Chapter list overlay
        if self.chapter_list_visible {
            self.render_chapter_list(frame, text_area);
        }
    }
}

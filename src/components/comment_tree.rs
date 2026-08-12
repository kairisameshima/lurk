use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::action::Action;
use crate::api::types::{flatten_comments, FlatComment, Story};
use crate::config::*;

use super::Component;

pub struct CommentTree {
    pub story: Option<Story>,
    pub comments: Vec<FlatComment>,
    pub selected: usize,
    /// Raw line offset for the comment area (not comment index)
    pub line_offset: usize,
    pub loading: bool,
    pub error: Option<String>,
    selection_moved: bool,
    last_width: usize,
}

impl CommentTree {
    pub fn new() -> Self {
        Self {
            story: None,
            comments: Vec::new(),
            selected: 0,
            line_offset: 0,
            loading: false,
            error: None,
            selection_moved: false,
            last_width: 80,
        }
    }

    pub fn open(&mut self, story: Story) {
        self.story = Some(story);
        self.comments.clear();
        self.selected = 0;
        self.line_offset = 0;
        self.loading = true;
        self.error = None;
        self.selection_moved = false;
    }

    /// Calculate the starting line number for a given comment index among visible comments.
    fn line_for_comment(&self, target_idx: usize, width: usize) -> usize {
        let visible = self.visible_indices();
        let mut line = self.story_body_line_count(width);
        for &idx in &visible {
            if idx == target_idx {
                return line;
            }
            line += self.comment_line_count(idx, width);
        }
        line
    }

    /// How many rendered lines a single comment takes (author + wrapped text + blank).
    fn comment_line_count(&self, idx: usize, width: usize) -> usize {
        let comment = &self.comments[idx];
        let text_width = width
            .saturating_sub(comment.depth * 2)
            .saturating_sub(2)
            .max(20);
        let text_lines = if comment.collapsed {
            0
        } else {
            textwrap::wrap(&comment.text, text_width).len()
        };
        1 + text_lines + 1 // author + text + blank
    }

    /// Total rendered lines for all visible comments.
    fn total_lines(&self, width: usize) -> usize {
        let visible = self.visible_indices();
        self.story_body_line_count(width)
            + visible
                .iter()
                .map(|&idx| self.comment_line_count(idx, width))
                .sum::<usize>()
    }

    /// Returns indices of comments that are currently visible (not hidden by a collapsed parent).
    fn visible_indices(&self) -> Vec<usize> {
        let mut indices = Vec::new();
        let mut i = 0;
        while i < self.comments.len() {
            indices.push(i);
            if self.comments[i].collapsed {
                // Skip all descendants
                i += self.comments[i].descendant_count + 1;
            } else {
                i += 1;
            }
        }
        indices
    }

    fn story_body_lines(&self, width: usize) -> Vec<Line<'static>> {
        let Some(story) = &self.story else {
            return Vec::new();
        };
        let Some(body) = &story.body_text else {
            return Vec::new();
        };

        let mut lines = Vec::new();
        let wrapped = textwrap::wrap(body, width.saturating_sub(2).max(20));
        for wl in wrapped {
            lines.push(Line::from(Span::styled(
                format!(" {wl}"),
                Style::default().fg(ratatui::style::Color::White),
            )));
        }

        if !lines.is_empty() {
            lines.push(Line::default());
        }

        lines
    }

    fn story_body_line_count(&self, width: usize) -> usize {
        self.story_body_lines(width).len()
    }

    fn move_to_next_visible(&mut self) {
        let visible = self.visible_indices();
        if let Some(pos) = visible.iter().position(|&idx| idx == self.selected) {
            if pos + 1 < visible.len() {
                self.selected = visible[pos + 1];
            }
        }
    }

    fn move_to_prev_visible(&mut self) {
        let visible = self.visible_indices();
        if let Some(pos) = visible.iter().position(|&idx| idx == self.selected) {
            if pos > 0 {
                self.selected = visible[pos - 1];
            }
        }
    }

    fn ensure_visible(&mut self, area_height: usize, width: usize) {
        if area_height == 0 || self.comments.is_empty() {
            return;
        }

        let sel_line = self.line_for_comment(self.selected, width);
        let sel_height = self.comment_line_count(self.selected, width);

        // Keep ~2 lines of margin above the selected comment
        let top_margin: usize = 2;
        let target_top = sel_line.saturating_sub(top_margin);

        // If selected comment is above viewport, scroll up to it
        if sel_line < self.line_offset {
            self.line_offset = sel_line;
        }
        // If selected comment's bottom is below viewport, scroll down
        else if sel_line + sel_height > self.line_offset + area_height {
            self.line_offset = (sel_line + sel_height).saturating_sub(area_height);
        }
        // Otherwise pin near top when scrolling down
        else if target_top > self.line_offset {
            self.line_offset = target_top;
        }
    }
}

impl Component for CommentTree {
    fn handle_action(&mut self, action: &Action) -> Option<Action> {
        match action {
            Action::CommentsLoaded(comments) => {
                self.comments = flatten_comments(comments);
                self.loading = false;
                self.error = None;
                None
            }
            Action::CommentsError(err) => {
                self.error = Some(err.clone());
                self.loading = false;
                None
            }
            Action::ArticleLoaded(text) => {
                if let Some(story) = &mut self.story {
                    story.body_text = Some(text.clone());
                }
                self.loading = false;
                self.error = None;
                None
            }
            Action::ArticleError(err) => {
                self.error = Some(err.clone());
                self.loading = false;
                None
            }
            Action::NextItem => {
                self.move_to_next_visible();
                self.selection_moved = true;
                None
            }
            Action::PrevItem => {
                self.move_to_prev_visible();
                self.selection_moved = true;
                None
            }
            Action::CollapseComment => {
                if let Some(comment) = self.comments.get_mut(self.selected) {
                    if comment.descendant_count > 0 {
                        comment.collapsed = true;
                    }
                }
                None
            }
            Action::ExpandComment => {
                if let Some(comment) = self.comments.get_mut(self.selected) {
                    comment.collapsed = false;
                }
                None
            }
            Action::ScrollUp(n) => {
                self.line_offset = self.line_offset.saturating_sub(*n as usize);
                None
            }
            Action::ScrollDown(n) => {
                let total = self.total_lines(self.last_width);
                self.line_offset = (self.line_offset + *n as usize).min(total.saturating_sub(1));
                None
            }
            _ => None,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let width = area.width as usize;
        self.last_width = width;
        if self.selection_moved {
            // header takes some lines; approximate available height for comments
            let header_approx = 4;
            let avail = (area.height as usize).saturating_sub(header_approx);
            self.ensure_visible(avail, width);
            self.selection_moved = false;
        }
        let mut lines: Vec<Line> = Vec::new();

        // Story header
        if let Some(story) = &self.story {
            let domain = story.display_url();
            let domain_part = if domain.is_empty() {
                String::new()
            } else {
                format!(" ({domain})")
            };

            lines.push(Line::from(vec![
                Span::styled(
                    &story.title,
                    Style::default()
                        .fg(ratatui::style::Color::White)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(domain_part, Style::default().fg(COLOR_URL)),
            ]));
            if story.source.is_rss() {
                lines.push(Line::from(vec![
                    Span::styled(format!("by {} ", story.author), Style::default().fg(COLOR_AUTHOR)),
                    Span::styled(format!("| {}", story.time_ago()), Style::default().fg(COLOR_META)),
                ]));
            } else {
                lines.push(Line::from(vec![
                    Span::styled(format!("▲ {} ", story.score), Style::default().fg(COLOR_SCORE)),
                    Span::styled(format!("by {} ", story.author), Style::default().fg(COLOR_AUTHOR)),
                    Span::styled(
                        format!("| {} | {} comments", story.time_ago(), story.comment_count),
                        Style::default().fg(COLOR_META),
                    ),
                ]));
            }
            lines.push(Line::from("─".repeat(width.min(80))));
            lines.push(Line::default());
        }

        let is_rss = self
            .story
            .as_ref()
            .map(|s| s.source.is_rss())
            .unwrap_or(false);

        let header_lines = lines.len();
        let mut content_lines = self.story_body_lines(width);

        if self.loading {
            let spinner_chars = ['|', '/', '-', '\\'];
            let idx = (chrono::Utc::now().timestamp_millis() / 100) as usize % spinner_chars.len();
            let what = if is_rss { "article" } else { "comments" };
            content_lines.push(Line::from(format!(
                " {} Loading {what}...",
                spinner_chars[idx]
            )));
            let available_height = (area.height as usize).saturating_sub(header_lines);
            let scrolled_lines: Vec<Line> = content_lines
                .into_iter()
                .skip(self.line_offset)
                .take(available_height)
                .collect();
            lines.extend(scrolled_lines);
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if let Some(err) = &self.error {
            content_lines.push(Line::from(Span::styled(
                format!(" Error: {err}"),
                Style::default().fg(ratatui::style::Color::Red),
            )));
            let available_height = (area.height as usize).saturating_sub(header_lines);
            let scrolled_lines: Vec<Line> = content_lines
                .into_iter()
                .skip(self.line_offset)
                .take(available_height)
                .collect();
            lines.extend(scrolled_lines);
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if self.comments.is_empty() {
            // RSS stories have no comment thread — the body IS the content, so
            // don't tack on a "No comments." line under the article.
            if !is_rss {
                content_lines.push(Line::from(Span::styled(
                    " No comments.",
                    Style::default().fg(COLOR_META),
                )));
            }
            let available_height = (area.height as usize).saturating_sub(header_lines);
            let scrolled_lines: Vec<Line> = content_lines
                .into_iter()
                .skip(self.line_offset)
                .take(available_height)
                .collect();
            lines.extend(scrolled_lines);
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        let available_height = (area.height as usize).saturating_sub(header_lines);

        // Define indent colors for visual depth cues
        let indent_colors = [
            ratatui::style::Color::Rgb(100, 100, 255),
            ratatui::style::Color::Rgb(255, 150, 100),
            ratatui::style::Color::Rgb(100, 200, 100),
            ratatui::style::Color::Rgb(200, 100, 200),
            ratatui::style::Color::Rgb(200, 200, 100),
            ratatui::style::Color::Rgb(100, 200, 200),
        ];

        let visible_idx = self.visible_indices();

        // Build all comment lines, then slice by line_offset
        let mut comment_lines = content_lines;

        for &idx in &visible_idx {
            let comment = &self.comments[idx];
            let is_selected = idx == self.selected;
            let indent: String = "│ ".repeat(comment.depth);
            let indent_color = if comment.depth > 0 {
                indent_colors[(comment.depth - 1) % indent_colors.len()]
            } else {
                COLOR_COMMENT_INDENT
            };

            let bg = if is_selected {
                Style::default().bg(COLOR_SELECTED_BG)
            } else {
                Style::default()
            };

            // Author line with collapse indicator
            let collapse_indicator = if comment.collapsed {
                Span::styled(
                    format!(" [+{}]", comment.descendant_count),
                    bg.fg(COLOR_ACCENT),
                )
            } else if comment.score != 0 {
                Span::styled(format!(" [{}]", comment.score), bg.fg(COLOR_META))
            } else {
                Span::default()
            };

            comment_lines.push(Line::from(vec![
                Span::styled(indent.clone(), bg.fg(indent_color)),
                Span::styled(
                    comment.author.clone(),
                    bg.fg(COLOR_AUTHOR).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" {}", comment.time_ago), bg.fg(COLOR_META)),
                collapse_indicator,
            ]));

            // Text lines — wrap to available width (skip for collapsed)
            if !comment.collapsed {
                let text_width = width
                    .saturating_sub(comment.depth * 2)
                    .saturating_sub(2)
                    .max(20);
                let wrapped = textwrap::wrap(&comment.text, text_width);
                for wl in &wrapped {
                    comment_lines.push(Line::from(vec![
                        Span::styled(indent.clone(), bg.fg(indent_color)),
                        Span::styled(wl.to_string(), bg.fg(ratatui::style::Color::White)),
                    ]));
                }
            }

            // Blank line separator
            comment_lines.push(Line::default());
        }

        // Scroll and take visible portion
        let scrolled_lines: Vec<Line> = comment_lines
            .into_iter()
            .skip(self.line_offset)
            .take(available_height)
            .collect();

        lines.extend(scrolled_lines);

        let p = Paragraph::new(lines);
        frame.render_widget(p, area);
    }
}

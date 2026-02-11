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
    pub scroll_offset: usize,
    pub loading: bool,
    pub error: Option<String>,
}

impl CommentTree {
    pub fn new() -> Self {
        Self {
            story: None,
            comments: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            loading: false,
            error: None,
        }
    }

    pub fn open(&mut self, story: Story) {
        self.story = Some(story);
        self.comments.clear();
        self.selected = 0;
        self.scroll_offset = 0;
        self.loading = true;
        self.error = None;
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

    fn ensure_visible(&mut self, area_height: usize) {
        if area_height == 0 {
            return;
        }
        let visible_idx = self.visible_indices();
        // Approximate: each comment takes ~4 lines, so viewport fits height/4 comments
        let viewport_count = (area_height / 4).max(1);

        let sel_pos = visible_idx
            .iter()
            .position(|&idx| idx == self.selected)
            .unwrap_or(0);
        let scroll_pos = visible_idx
            .iter()
            .position(|&idx| idx == self.scroll_offset)
            .unwrap_or(0);

        if sel_pos < scroll_pos {
            self.scroll_offset = visible_idx[sel_pos];
        } else if sel_pos >= scroll_pos + viewport_count {
            let new_scroll = sel_pos.saturating_sub(viewport_count - 1);
            self.scroll_offset = visible_idx[new_scroll];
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
            Action::NextItem => {
                self.move_to_next_visible();
                None
            }
            Action::PrevItem => {
                self.move_to_prev_visible();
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
            _ => None,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        self.ensure_visible(area.height as usize);
        let mut lines: Vec<Line> = Vec::new();
        let width = area.width as usize;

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
            lines.push(Line::from(vec![
                Span::styled(format!("▲ {} ", story.score), Style::default().fg(COLOR_SCORE)),
                Span::styled(format!("by {} ", story.author), Style::default().fg(COLOR_AUTHOR)),
                Span::styled(
                    format!("| {} | {} comments", story.time_ago(), story.comment_count),
                    Style::default().fg(COLOR_META),
                ),
            ]));
            // Self-text body (Reddit text posts, HN Ask/Show)
            if let Some(body) = &story.body_text {
                lines.push(Line::default());
                let wrapped = textwrap::wrap(body, width.saturating_sub(2).max(20));
                for wl in &wrapped {
                    lines.push(Line::from(Span::styled(
                        format!(" {wl}"),
                        Style::default().fg(ratatui::style::Color::White),
                    )));
                }
            }

            lines.push(Line::from("─".repeat(width.min(80))));
            lines.push(Line::default());
        }

        let header_lines = lines.len();

        if self.loading {
            let spinner_chars = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
            let idx = (chrono::Utc::now().timestamp_millis() / 100) as usize % spinner_chars.len();
            lines.push(Line::from(format!(" {} Loading comments...", spinner_chars[idx])));
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if let Some(err) = &self.error {
            lines.push(Line::from(Span::styled(
                format!(" Error: {err}"),
                Style::default().fg(ratatui::style::Color::Red),
            )));
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        if self.comments.is_empty() {
            lines.push(Line::from(Span::styled(
                " No comments.",
                Style::default().fg(COLOR_META),
            )));
            let p = Paragraph::new(lines);
            frame.render_widget(p, area);
            return;
        }

        let available_height = (area.height as usize).saturating_sub(header_lines);
        let scroll = self.scroll_offset;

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

        // Calculate how many raw lines to skip for scroll_offset
        let scroll_pos = visible_idx
            .iter()
            .position(|&idx| idx == scroll)
            .unwrap_or(0);
        let mut skip_lines = 0;
        for &idx in &visible_idx[..scroll_pos] {
            let comment = &self.comments[idx];
            let text_width = width
                .saturating_sub(comment.depth * 2)
                .saturating_sub(2)
                .max(20);
            let wrapped = textwrap::wrap(&comment.text, text_width);
            skip_lines += 1 + wrapped.len() + 1; // author + text lines + blank
        }

        // Build visible comment lines (only non-collapsed)
        let mut comment_lines: Vec<Line> = Vec::new();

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
            .skip(skip_lines)
            .take(available_height)
            .collect();

        lines.extend(scrolled_lines);

        let p = Paragraph::new(lines);
        frame.render_widget(p, area);
    }
}

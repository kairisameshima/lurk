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

    fn ensure_visible(&mut self, area_height: usize) {
        if area_height == 0 {
            return;
        }
        // Approximate: each comment takes ~4 lines, so visible count ≈ height/4
        let visible = (area_height / 4).max(1);
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + visible {
            self.scroll_offset = self.selected - visible + 1;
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
                if !self.comments.is_empty() && self.selected < self.comments.len() - 1 {
                    self.selected += 1;
                }
                None
            }
            Action::PrevItem => {
                if self.selected > 0 {
                    self.selected -= 1;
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

        // Calculate how many raw lines to skip for scroll_offset
        let mut skip_lines = 0;
        for (i, comment) in self.comments.iter().enumerate() {
            if i >= scroll {
                break;
            }
            let text_width = width
                .saturating_sub(comment.depth * 2)
                .saturating_sub(2)
                .max(20);
            let wrapped = textwrap::wrap(&comment.text, text_width);
            skip_lines += 1 + wrapped.len() + 1; // author + text lines + blank
        }

        // Build visible comment lines
        let mut comment_lines: Vec<Line> = Vec::new();
        let mut comment_idx = 0;

        for comment in &self.comments {
            let is_selected = comment_idx == self.selected;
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

            // Author line
            let score_span = if comment.score != 0 {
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
                score_span,
            ]));

            // Text lines — wrap to available width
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

            // Blank line separator
            comment_lines.push(Line::default());
            comment_idx += 1;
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

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
};

use crate::action::Action;
use crate::api::types::Story;
use crate::config::*;

use super::Component;

pub struct StoryList {
    pub stories: Vec<Story>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub loading: bool,
    pub error: Option<String>,
    pub filter: Option<String>,
}

impl StoryList {
    pub fn new() -> Self {
        Self {
            stories: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            loading: true,
            error: None,
            filter: None,
        }
    }

    pub fn selected_story(&self) -> Option<&Story> {
        let filtered = self.filtered_stories();
        filtered.get(self.selected).copied()
    }

    pub fn filtered_stories(&self) -> Vec<&Story> {
        match &self.filter {
            Some(query) => {
                let q = query.to_lowercase();
                self.stories
                    .iter()
                    .filter(|s| s.title.to_lowercase().contains(&q))
                    .collect()
            }
            None => self.stories.iter().collect(),
        }
    }

    fn visible_height(&self, area: Rect) -> usize {
        // Each story takes 2 lines
        (area.height as usize).saturating_sub(2) / 2
    }

    fn ensure_visible(&mut self, area_height: u16) {
        let visible = ((area_height as usize).saturating_sub(2)) / 2;
        if visible == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + visible {
            self.scroll_offset = self.selected - visible + 1;
        }
    }
}

impl Component for StoryList {
    fn handle_action(&mut self, action: &Action) -> Option<Action> {
        match action {
            Action::NextItem => {
                let count = self.filtered_stories().len();
                if count > 0 && self.selected < count - 1 {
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
            Action::StoriesLoaded(_, stories) => {
                self.stories = stories.clone();
                self.selected = 0;
                self.scroll_offset = 0;
                self.loading = false;
                self.error = None;
                None
            }
            Action::StoriesError(_, err) => {
                self.error = Some(err.clone());
                self.loading = false;
                None
            }
            Action::LoadStories(_) => {
                self.loading = true;
                self.error = None;
                self.stories.clear();
                self.selected = 0;
                self.scroll_offset = 0;
                None
            }
            Action::ScrollUp(n) => {
                self.scroll_offset = self.scroll_offset.saturating_sub(*n as usize);
                None
            }
            Action::ScrollDown(n) => {
                let count = self.filtered_stories().len();
                if count > 0 {
                    self.scroll_offset = (self.scroll_offset + *n as usize).min(count.saturating_sub(1));
                }
                None
            }
            _ => None,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        if self.loading {
            let spinner_chars = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
            let idx = (chrono::Utc::now().timestamp_millis() / 100) as usize % spinner_chars.len();
            let text = format!(" {} Loading stories...", spinner_chars[idx]);
            let p = Paragraph::new(text).style(Style::default().fg(COLOR_META));
            frame.render_widget(p, area);
            return;
        }

        if let Some(err) = &self.error {
            let text = format!(" Error: {err}");
            let p = Paragraph::new(text).style(Style::default().fg(ratatui::style::Color::Red));
            frame.render_widget(p, area);
            return;
        }

        if self.filtered_stories().is_empty() {
            let text = if self.filter.is_some() {
                " No stories match your filter."
            } else {
                " No stories loaded."
            };
            let p = Paragraph::new(text).style(Style::default().fg(COLOR_META));
            frame.render_widget(p, area);
            return;
        }

        self.ensure_visible(area.height);
        let visible_height = self.visible_height(area);
        let scroll = self.scroll_offset;

        let filtered = self.filtered_stories();
        let mut lines: Vec<Line> = Vec::new();

        for (idx, story) in filtered.iter().enumerate().skip(scroll).take(visible_height) {
            let is_selected = idx == self.selected;
            let num = idx + 1;

            let domain = story.display_url();
            let domain_part = if domain.is_empty() {
                String::new()
            } else {
                format!(" ({domain})")
            };

            // Line 1: number, score, title, domain
            let title_style = if is_selected {
                Style::default()
                    .fg(ratatui::style::Color::White)
                    .bg(COLOR_SELECTED_BG)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(ratatui::style::Color::White)
            };

            let bg = if is_selected {
                Style::default().bg(COLOR_SELECTED_BG)
            } else {
                Style::default()
            };

            let line1 = Line::from(vec![
                Span::styled(format!(" {num:>2}. "), bg.fg(COLOR_META)),
                Span::styled(format!("▲ {:<4}", story.score), bg.fg(COLOR_SCORE)),
                Span::styled(&story.title, title_style),
                Span::styled(domain_part, bg.fg(COLOR_URL)),
            ]);

            // Line 2: author, time, comments
            let line2 = Line::from(vec![
                Span::styled("         ", bg),
                Span::styled(format!("by {} ", story.author), bg.fg(COLOR_AUTHOR)),
                Span::styled(
                    format!("| {} | {} comments", story.time_ago(), story.comment_count),
                    bg.fg(COLOR_META),
                ),
            ]);

            lines.push(line1);
            lines.push(line2);
        }

        let block = Block::default()
            .borders(Borders::NONE)
            .padding(Padding::ZERO);

        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }
}

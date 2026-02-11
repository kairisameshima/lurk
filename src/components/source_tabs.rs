use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::api::types::Source;
use crate::config::*;

use super::Component;

pub struct SourceTabs {
    pub sources: Vec<Source>,
    pub active: usize,
}

impl SourceTabs {
    pub fn new(sources: Vec<Source>) -> Self {
        Self {
            sources,
            active: 0,
        }
    }

    pub fn active_source(&self) -> &Source {
        &self.sources[self.active]
    }

    pub fn next(&mut self) {
        self.active = (self.active + 1) % self.sources.len();
    }

    pub fn prev(&mut self) {
        if self.active == 0 {
            self.active = self.sources.len() - 1;
        } else {
            self.active -= 1;
        }
    }

    pub fn select(&mut self, index: usize) {
        if index < self.sources.len() {
            self.active = index;
        }
    }

    pub fn add_subreddit(&mut self, name: &str) {
        let source = Source::Reddit(name.to_string());
        // Check if already exists
        if let Some(idx) = self.sources.iter().position(|s| s == &source) {
            self.active = idx;
        } else {
            self.sources.push(source);
            self.active = self.sources.len() - 1;
        }
    }
}

impl Component for SourceTabs {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let mut spans: Vec<Span> = vec![Span::raw("  ")];

        for (i, source) in self.sources.iter().enumerate() {
            let label = format!(" {} ", source.label());
            let is_active = i == self.active;

            if is_active {
                spans.push(Span::styled(
                    format!("[{label}]"),
                    Style::default()
                        .fg(COLOR_TAB_ACTIVE)
                        .add_modifier(Modifier::BOLD),
                ));
            } else {
                spans.push(Span::styled(
                    format!(" {label} "),
                    Style::default().fg(COLOR_TAB_INACTIVE),
                ));
            }

            spans.push(Span::raw(" "));
        }

        let line = Line::from(spans);
        let p = Paragraph::new(line);
        frame.render_widget(p, area);
    }
}

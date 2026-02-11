use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::api::types::Source;
use crate::config::*;

use super::Component;

pub struct StatusBar {
    pub source: Source,
    pub item_count: usize,
    pub viewing_comments: bool,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            source: Source::HackerNews(crate::api::types::HnSection::Top),
            item_count: 0,
            viewing_comments: false,
        }
    }
}

impl Component for StatusBar {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let source_label = self.source.label();

        let context = if self.viewing_comments {
            format!("{source_label} > Comments")
        } else {
            format!("{source_label} | {} items", self.item_count)
        };

        let keys = if self.viewing_comments {
            "j/k:nav  h/l:collapse/expand  o:open  Esc:back  q:quit"
        } else {
            "j/k:nav  Enter:comments  o:open  Tab:source  /:search  ?:help  q:quit"
        };

        let line = Line::from(vec![
            Span::styled(
                format!("  {context}"),
                Style::default()
                    .fg(ratatui::style::Color::White)
                    .bg(COLOR_STATUS_BG),
            ),
            Span::styled(
                " | ",
                Style::default()
                    .fg(COLOR_META)
                    .bg(COLOR_STATUS_BG),
            ),
            Span::styled(
                keys,
                Style::default()
                    .fg(COLOR_META)
                    .bg(COLOR_STATUS_BG),
            ),
            // Fill the rest with background
            Span::styled(
                " ".repeat(area.width as usize),
                Style::default().bg(COLOR_STATUS_BG),
            ),
        ]);

        let p = Paragraph::new(line);
        frame.render_widget(p, area);
    }
}

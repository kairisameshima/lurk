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

#[derive(Debug, Clone)]
pub enum ViewMode {
    Stories,
    Comments,
    Library(usize),
    Reading {
        chapter: Option<String>,
        annotations: bool,
    },
}

pub struct StatusBar {
    pub source: Source,
    pub item_count: usize,
    pub viewing_comments: bool,
    pub view: ViewMode,
    pub min_comments: Option<i64>,
    pub loading_more: bool,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            source: Source::HackerNews(crate::api::types::HnSection::Top),
            item_count: 0,
            viewing_comments: false,
            view: ViewMode::Stories,
            min_comments: None,
            loading_more: false,
        }
    }
}

impl Component for StatusBar {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let (context, keys) = match &self.view {
            ViewMode::Stories => {
                let source_label = self.source.label();
                let filter = match self.min_comments {
                    Some(min) => format!(" | ≥{min} comments"),
                    None => String::new(),
                };
                let more = if self.loading_more { " | loading…" } else { "" };
                (
                    format!("{source_label} | {} items{filter}{more}", self.item_count),
                    "j/k:nav  Enter:comments  o:open  Tab:source  /:search  b:build  ?:help  q:quit",
                )
            }
            ViewMode::Comments => {
                let source_label = self.source.label();
                (
                    format!("{source_label} > Comments"),
                    "j/k:nav  h/l:fold  o:open  Esc:back  q:quit",
                )
            }
            ViewMode::Library(n) => (
                format!("cargo build | {n} crates"),
                "j/k:nav  Enter:compile  Esc:back  q:quit",
            ),
            ViewMode::Reading { ref chapter, annotations } => {
                let ch_display = chapter
                    .as_deref()
                    .unwrap_or("warnings");
                let ann = if *annotations { " [annotations ON]" } else { "" };
                (
                    format!("cargo build --release | {ch_display}{ann}"),
                    "j/k:scroll  c:chapters  a:annotations  Esc:back  q:quit",
                )
            }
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

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::action::Action;
use crate::config::*;
use crate::pdf::BookEntry;

use super::Component;

/// Fake crate name generator: converts book title into a plausible Rust crate name
fn fake_crate_name(title: &str) -> String {
    let words: Vec<&str> = title.split_whitespace().collect();
    let name = if words.len() <= 2 {
        words.join("-").to_lowercase()
    } else {
        // Take first 2-3 words
        words[..3.min(words.len())].join("-").to_lowercase()
    };
    // Remove non-alphanumeric except hyphens
    name.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect()
}

/// Deterministic fake version from title hash
fn fake_version(title: &str) -> String {
    let hash: u32 = title.bytes().fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let major = hash % 3;
    let minor = (hash / 3) % 20;
    let patch = (hash / 60) % 15;
    format!("{major}.{minor}.{patch}")
}

pub struct BookList {
    pub books: Vec<BookEntry>,
    pub selected: usize,
    pub scroll_offset: usize,
}

impl BookList {
    pub fn new(books: Vec<BookEntry>) -> Self {
        Self {
            books,
            selected: 0,
            scroll_offset: 0,
        }
    }

    pub fn selected_book(&self) -> Option<&BookEntry> {
        self.books.get(self.selected)
    }

    fn ensure_visible(&mut self, area_height: u16) {
        let visible = (area_height as usize).saturating_sub(2);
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

impl Component for BookList {
    fn handle_action(&mut self, action: &Action) -> Option<Action> {
        match action {
            Action::NextItem => {
                if !self.books.is_empty() && self.selected < self.books.len() - 1 {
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
            Action::ScrollUp(n) => {
                self.scroll_offset = self.scroll_offset.saturating_sub(*n as usize);
                None
            }
            Action::ScrollDown(n) => {
                if !self.books.is_empty() {
                    self.scroll_offset = (self.scroll_offset + *n as usize)
                        .min(self.books.len().saturating_sub(1));
                }
                None
            }
            _ => None,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        if self.books.is_empty() {
            let p = Paragraph::new("   No books found in pdfs/ directory (supports .pdf, .epub).")
                .style(Style::default().fg(COLOR_META));
            frame.render_widget(p, area);
            return;
        }

        self.ensure_visible(area.height);
        let visible_count = (area.height as usize).saturating_sub(2);
        let scroll = self.scroll_offset;

        let mut lines: Vec<Line> = Vec::new();

        // Header line mimicking cargo output
        lines.push(Line::from(Span::styled(
            "   Compiling workspace (dev) ...",
            Style::default().fg(COLOR_COMPILING),
        )));
        lines.push(Line::default());

        for (idx, book) in self.books.iter().enumerate().skip(scroll).take(visible_count) {
            let is_selected = idx == self.selected;
            let crate_name = fake_crate_name(&book.title);
            let version = fake_version(&book.title);

            let bg = if is_selected {
                Style::default().bg(COLOR_SELECTED_BG)
            } else {
                Style::default()
            };

            let line = Line::from(vec![
                Span::styled("   Compiling ", bg.fg(COLOR_COMPILING).add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!("{crate_name} "),
                    if is_selected {
                        bg.fg(ratatui::style::Color::White).add_modifier(Modifier::BOLD)
                    } else {
                        bg.fg(ratatui::style::Color::White)
                    },
                ),
                Span::styled(format!("v{version}"), bg.fg(COLOR_META)),
            ]);

            lines.push(line);
        }

        let p = Paragraph::new(lines);
        frame.render_widget(p, area);
    }
}

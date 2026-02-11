use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::config::*;

use super::Component;

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Normal,
    Search,
    Command,
}

pub struct CommandBar {
    pub mode: InputMode,
    pub input: String,
    pub cursor_pos: usize,
}

impl CommandBar {
    pub fn new() -> Self {
        Self {
            mode: InputMode::Normal,
            input: String::new(),
            cursor_pos: 0,
        }
    }

    pub fn activate_search(&mut self) {
        self.mode = InputMode::Search;
        self.input.clear();
        self.cursor_pos = 0;
    }

    pub fn activate_command(&mut self) {
        self.mode = InputMode::Command;
        self.input.clear();
        self.cursor_pos = 0;
    }

    pub fn cancel(&mut self) {
        self.mode = InputMode::Normal;
        self.input.clear();
        self.cursor_pos = 0;
    }

    pub fn insert_char(&mut self, c: char) {
        self.input.insert(self.cursor_pos, c);
        self.cursor_pos += 1;
    }

    pub fn delete_char(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.input.remove(self.cursor_pos);
        }
    }

    pub fn submit(&mut self) -> Option<String> {
        if self.input.is_empty() {
            self.cancel();
            return None;
        }
        let result = self.input.clone();
        self.input.clear();
        self.cursor_pos = 0;
        self.mode = InputMode::Normal;
        Some(result)
    }

    pub fn is_active(&self) -> bool {
        self.mode != InputMode::Normal
    }
}

impl Component for CommandBar {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let (prefix, style) = match self.mode {
            InputMode::Normal => (
                " ",
                Style::default().fg(COLOR_META).bg(COLOR_STATUS_BG),
            ),
            InputMode::Search => (
                " / ",
                Style::default()
                    .fg(ratatui::style::Color::White)
                    .bg(COLOR_STATUS_BG),
            ),
            InputMode::Command => (
                " : ",
                Style::default()
                    .fg(ratatui::style::Color::White)
                    .bg(COLOR_STATUS_BG),
            ),
        };

        let cursor = if self.is_active() { "█" } else { "" };

        let line = Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(&self.input, style),
            Span::styled(cursor, style),
            Span::styled(
                " ".repeat(area.width as usize),
                Style::default().bg(COLOR_STATUS_BG),
            ),
        ]);

        let p = Paragraph::new(line);
        frame.render_widget(p, area);
    }
}

use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Padding, Paragraph},
};

use crate::config::*;

use super::Component;

pub struct HelpOverlay {
    pub visible: bool,
}

impl HelpOverlay {
    pub fn new() -> Self {
        Self { visible: false }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }
}

const BINDINGS: &[(&str, &str)] = &[
    ("j/s / ↓", "Next item"),
    ("k/f / ↑", "Previous item"),
    ("Enter", "Open comments"),
    ("o", "Open link in browser"),
    ("h/r / ←", "Collapse comment tree"),
    ("l/t / →", "Expand comment tree"),
    ("b", "Build output (library)"),
    ("c", "Chapter list (in reader)"),
    ("a", "Toggle glossary annotations (reader)"),
    ("Esc", "Go back"),
    ("Tab", "Next source"),
    ("Shift+Tab", "Previous source"),
    ("1-7", "HN section (Top/New/Best/Ask/Show/Jobs/Active)"),
    ("/", "Search / filter stories"),
    (":comments <n>", "Show only stories with ≥ n comments"),
    (":sub <name>", "Switch to subreddit"),
    (":build", "Open PDF library"),
    ("?", "Toggle this help"),
    ("q", "Quit"),
];

impl Component for HelpOverlay {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        let popup_width = 50u16.min(area.width.saturating_sub(4));
        let popup_height = (BINDINGS.len() as u16 + 4).min(area.height.saturating_sub(4));

        let [popup_area] = Layout::horizontal([Constraint::Length(popup_width)])
            .flex(Flex::Center)
            .areas(area);
        let [popup_area] = Layout::vertical([Constraint::Length(popup_height)])
            .flex(Flex::Center)
            .areas(popup_area);

        frame.render_widget(Clear, popup_area);

        let mut lines: Vec<Line> = vec![
            Line::from(Span::styled(
                " Keybindings",
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::default(),
        ];

        for (key, desc) in BINDINGS {
            lines.push(Line::from(vec![
                Span::styled(
                    format!(" {key:<16}"),
                    Style::default()
                        .fg(ratatui::style::Color::White)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(*desc, Style::default().fg(COLOR_META)),
            ]));
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(COLOR_ACCENT))
            .padding(Padding::new(1, 1, 0, 0))
            .title(" ? Help ")
            .title_style(Style::default().fg(COLOR_ACCENT));

        let p = Paragraph::new(lines).block(block);
        frame.render_widget(p, popup_area);
    }
}

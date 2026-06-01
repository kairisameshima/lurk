pub mod book_list;
pub mod book_reader;
pub mod command_bar;
pub mod comment_tree;
pub mod help_overlay;
pub mod source_tabs;
pub mod status_bar;
pub mod story_list;

use ratatui::Frame;
use ratatui::layout::Rect;

use crate::action::Action;

pub trait Component {
    fn handle_action(&mut self, action: &Action) -> Option<Action> {
        let _ = action;
        None
    }
    fn render(&mut self, frame: &mut Frame, area: Rect);
}

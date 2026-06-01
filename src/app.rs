use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use tokio::sync::mpsc;

use crate::action::Action;
use crate::api::hn::HnClient;
use crate::api::reddit::RedditClient;
use crate::api::types::{HnSection, Source};
use crate::components::book_list::BookList;
use crate::components::book_reader::BookReader;
use crate::components::command_bar::{CommandBar, InputMode};
use crate::components::comment_tree::CommentTree;
use crate::components::help_overlay::HelpOverlay;
use crate::components::source_tabs::SourceTabs;
use crate::components::status_bar::StatusBar;
use crate::components::story_list::StoryList;
use crate::components::Component;
use crate::config::{DEFAULT_SUBREDDITS, LIBRARY_DIRS};
use crate::event::{Event, EventHandler};
use crate::pdf;
use crate::tui;

#[derive(Debug, Clone, Copy, PartialEq)]
enum View {
    Stories,
    Comments,
    Library,
    Reading,
}

pub struct App {
    pub running: bool,
    view: View,
    source_tabs: SourceTabs,
    story_list: StoryList,
    comment_tree: CommentTree,
    book_list: BookList,
    book_reader: BookReader,
    status_bar: StatusBar,
    command_bar: CommandBar,
    help_overlay: HelpOverlay,
    action_tx: mpsc::UnboundedSender<Action>,
    action_rx: mpsc::UnboundedReceiver<Action>,
}

impl App {
    pub fn new() -> Self {
        let (action_tx, action_rx) = mpsc::unbounded_channel();

        // Build source list: HN sections + default subreddits
        let mut sources: Vec<Source> = vec![
            Source::HackerNews(HnSection::Top),
            Source::HackerNews(HnSection::New),
        ];
        for sub in DEFAULT_SUBREDDITS {
            sources.push(Source::Reddit(sub.to_string()));
        }

        // Scan PDFs directory
        let books = pdf::scan_library(LIBRARY_DIRS);

        Self {
            running: true,
            view: View::Stories,
            source_tabs: SourceTabs::new(sources),
            story_list: StoryList::new(),
            comment_tree: CommentTree::new(),
            book_list: BookList::new(books),
            book_reader: BookReader::new(),
            status_bar: StatusBar::new(),
            command_bar: CommandBar::new(),
            help_overlay: HelpOverlay::new(),
            action_tx,
            action_rx,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut terminal = tui::init()?;
        let mut events = EventHandler::new(crate::config::TICK_RATE_MS);

        // Load initial stories
        let initial_source = self.source_tabs.active_source().clone();
        self.handle_action(Action::LoadStories(initial_source));

        while self.running {
            // Draw
            terminal.draw(|frame| {
                self.render(frame);
            })?;

            // Process events and async action results
            tokio::select! {
                event = events.next() => {
                    match event? {
                        Event::Key(key) => {
                            let action = self.handle_key(key);
                            self.handle_action(action);
                        }
                        Event::Mouse(mouse) => {
                            let action = self.handle_mouse(mouse);
                            self.handle_action(action);
                        }
                        Event::Tick => {}
                        Event::Resize(_, _) => {}
                    }
                }
                Some(action) = self.action_rx.recv() => {
                    self.handle_action(action);
                }
            }

            // Drain any pending async actions
            while let Ok(action) = self.action_rx.try_recv() {
                self.handle_action(action);
            }
        }

        tui::restore()?;
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) -> Action {
        // If command bar is active, handle input keys
        if self.command_bar.is_active() {
            return self.handle_input_key(key);
        }

        // If help is visible, any key closes it
        if self.help_overlay.visible {
            if key.code == KeyCode::Char('?') || key.code == KeyCode::Esc {
                self.help_overlay.toggle();
            }
            return Action::None;
        }

        match key.code {
            KeyCode::Char('q') => Action::Quit,
            // Navigation: j/k (QWERTY) + s/f (Colemak) + arrows
            KeyCode::Char('j') | KeyCode::Char('s') | KeyCode::Down => Action::NextItem,
            KeyCode::Char('k') | KeyCode::Char('f') | KeyCode::Up => Action::PrevItem,
            KeyCode::Enter => match self.view {
                View::Stories => Action::OpenComments,
                View::Library => {
                    if let Some(book) = self.book_list.selected_book() {
                        Action::LoadBook(book.path.clone())
                    } else {
                        Action::None
                    }
                }
                View::Reading => {
                    if self.book_reader.chapter_list_visible {
                        Action::GoToChapter(self.book_reader.chapter_list_selected)
                    } else {
                        Action::None
                    }
                }
                _ => Action::None,
            },
            KeyCode::Char('o') => Action::OpenLink,
            KeyCode::Char('b') => {
                if self.view == View::Stories {
                    Action::OpenLibrary
                } else {
                    Action::None
                }
            }
            KeyCode::Char('c') => {
                if self.view == View::Reading {
                    Action::ToggleChapterList
                } else {
                    Action::None
                }
            }
            KeyCode::Char('a') => {
                if self.view == View::Reading {
                    Action::ToggleAnnotations
                } else {
                    Action::None
                }
            }
            // Collapse/expand: h/l (QWERTY) + r/t (Colemak) + arrows
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('r') => {
                if self.view == View::Comments {
                    Action::CollapseComment
                } else {
                    Action::None
                }
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('t') => {
                if self.view == View::Comments {
                    Action::ExpandComment
                } else {
                    Action::None
                }
            }
            KeyCode::Esc => match self.view {
                View::Comments => Action::GoBack,
                View::Library => Action::GoBack,
                View::Reading => {
                    if self.book_reader.chapter_list_visible {
                        Action::ToggleChapterList
                    } else {
                        Action::GoBack
                    }
                }
                _ => Action::None,
            },
            KeyCode::Tab => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    Action::PrevSource
                } else {
                    Action::NextSource
                }
            }
            KeyCode::BackTab => Action::PrevSource,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('/') => Action::EnterSearch,
            KeyCode::Char(':') => Action::EnterCommand,
            // Number keys for HN sections
            KeyCode::Char('1') => Action::SelectHnSection(HnSection::Top),
            KeyCode::Char('2') => Action::SelectHnSection(HnSection::New),
            KeyCode::Char('3') => Action::SelectHnSection(HnSection::Best),
            KeyCode::Char('4') => Action::SelectHnSection(HnSection::Ask),
            KeyCode::Char('5') => Action::SelectHnSection(HnSection::Show),
            KeyCode::Char('6') => Action::SelectHnSection(HnSection::Jobs),
            _ => Action::None,
        }
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) -> Action {
        match mouse.kind {
            MouseEventKind::ScrollUp => Action::ScrollUp(3),
            MouseEventKind::ScrollDown => Action::ScrollDown(3),
            _ => Action::None,
        }
    }

    fn handle_input_key(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc => {
                let was_search = self.command_bar.mode == InputMode::Search;
                self.command_bar.cancel();
                if was_search {
                    self.story_list.filter = None;
                }
                Action::None
            }
            KeyCode::Enter => {
                let mode = self.command_bar.mode.clone();
                if let Some(input) = self.command_bar.submit() {
                    match mode {
                        InputMode::Search => Action::SubmitInput(input),
                        InputMode::Command => {
                            // Parse command
                            let trimmed = input.trim();
                            if trimmed == "build" || trimmed == "make" {
                                Action::OpenLibrary
                            } else if let Some(sub) = trimmed.strip_prefix("sub ") {
                                Action::SwitchSubreddit(sub.trim().to_string())
                            } else if let Some(sub) = trimmed.strip_prefix("r/") {
                                Action::SwitchSubreddit(sub.trim().to_string())
                            } else if !trimmed.is_empty() {
                                // Bare name — treat as subreddit
                                Action::SwitchSubreddit(trimmed.to_string())
                            } else {
                                Action::None
                            }
                        }
                        InputMode::Normal => Action::None,
                    }
                } else {
                    Action::None
                }
            }
            KeyCode::Backspace => {
                self.command_bar.delete_char();
                // Live search update
                if self.command_bar.mode == InputMode::Search {
                    self.story_list.filter = if self.command_bar.input.is_empty() {
                        None
                    } else {
                        Some(self.command_bar.input.clone())
                    };
                    self.story_list.selected = 0;
                    self.story_list.scroll_offset = 0;
                }
                Action::None
            }
            KeyCode::Char(c) => {
                self.command_bar.insert_char(c);
                // Live search update
                if self.command_bar.mode == InputMode::Search {
                    self.story_list.filter = Some(self.command_bar.input.clone());
                    self.story_list.selected = 0;
                    self.story_list.scroll_offset = 0;
                }
                Action::None
            }
            _ => Action::None,
        }
    }

    fn dispatch(&self, action: Action) {
        let _ = self.action_tx.send(action);
    }

    fn handle_action(&mut self, action: Action) {
        match &action {
            Action::Quit => {
                self.save_reading_progress();
                self.running = false;
            }
            Action::NextItem | Action::PrevItem | Action::CollapseComment | Action::ExpandComment
            | Action::ScrollUp(_) | Action::ScrollDown(_) => {
                match self.view {
                    View::Stories => {
                        self.story_list.handle_action(&action);
                    }
                    View::Comments => {
                        self.comment_tree.handle_action(&action);
                    }
                    View::Library => {
                        self.book_list.handle_action(&action);
                    }
                    View::Reading => {
                        self.book_reader.handle_action(&action);
                    }
                }
                self.update_status_bar();
            }
            Action::OpenComments => {
                if let Some(story) = self.story_list.selected_story().cloned() {
                    self.view = View::Comments;
                    self.comment_tree.open(story.clone());
                    self.update_status_bar();

                    // Spawn async comment fetch
                    let tx = self.action_tx.clone();
                    let source = story.source.clone();
                    let story_id = story.source_id.clone();
                    let permalink = story.permalink.clone();
                    tokio::spawn(async move {
                        let result = match &source {
                            Source::HackerNews(_) => {
                                let client = HnClient::new();
                                client.fetch_comments(&story_id).await
                            }
                            Source::Reddit(_) => {
                                let client = RedditClient::new();
                                // Extract reddit permalink path
                                let path = permalink
                                    .strip_prefix("https://www.reddit.com")
                                    .unwrap_or(&permalink);
                                client.fetch_comments(path).await
                            }
                        };
                        match result {
                            Ok(comments) => {
                                let _ = tx.send(Action::CommentsLoaded(comments));
                            }
                            Err(e) => {
                                let _ = tx.send(Action::CommentsError(e.to_string()));
                            }
                        }
                    });
                }
            }
            Action::OpenLink => {
                let url = match self.view {
                    View::Stories => self
                        .story_list
                        .selected_story()
                        .and_then(|s| s.url.clone().or_else(|| Some(s.permalink.clone()))),
                    View::Comments => self
                        .comment_tree
                        .story
                        .as_ref()
                        .and_then(|s| s.url.clone().or_else(|| Some(s.permalink.clone()))),
                    View::Library | View::Reading => None,
                };
                if let Some(url) = url {
                    let _ = open::that(&url);
                }
            }
            Action::GoBack => {
                match self.view {
                    View::Comments => self.view = View::Stories,
                    View::Library => self.view = View::Stories,
                    View::Reading => {
                        self.save_reading_progress();
                        self.view = View::Library;
                    }
                    View::Stories => {}
                }
                self.update_status_bar();
            }
            Action::OpenLibrary => {
                // Rescan in case new PDFs were added
                self.book_list.books = pdf::scan_library(LIBRARY_DIRS);
                self.view = View::Library;
                self.update_status_bar();
            }
            Action::LoadBook(path) => {
                let filename = path
                    .file_name()
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.book_reader.open_loading(filename);
                let tx = self.action_tx.clone();
                let path = path.clone();
                tokio::task::spawn_blocking(move || {
                    match pdf::extract_book(&path) {
                        Ok(content) => {
                            let _ = tx.send(Action::BookLoaded(content));
                        }
                        Err(e) => {
                            let _ = tx.send(Action::BookError(e.to_string()));
                        }
                    }
                });
                self.view = View::Reading;
                self.update_status_bar();
            }
            Action::BookLoaded(content) => {
                self.book_reader.set_content(content.clone());
                // Restore saved reading position
                if let Some(filename) = &self.book_reader.current_filename {
                    if let Some(offset) = pdf::get_progress(filename) {
                        self.book_reader.restore_offset(offset);
                    }
                }
            }
            Action::BookError(err) => {
                self.book_reader.set_error(err.clone());
            }
            Action::ToggleChapterList | Action::GoToChapter(_) | Action::ToggleAnnotations => {
                self.book_reader.handle_action(&action);
                self.update_status_bar();
            }
            Action::NextSource => {
                self.source_tabs.next();
                let source = self.source_tabs.active_source().clone();
                self.view = View::Stories;
                self.dispatch(Action::LoadStories(source));
                self.update_status_bar();
            }
            Action::PrevSource => {
                self.source_tabs.prev();
                let source = self.source_tabs.active_source().clone();
                self.view = View::Stories;
                self.dispatch(Action::LoadStories(source));
                self.update_status_bar();
            }
            Action::SelectHnSection(section) => {
                let target = Source::HackerNews(*section);
                if let Some(idx) = self.source_tabs.sources.iter().position(|s| s == &target) {
                    self.source_tabs.select(idx);
                } else {
                    // Add this section and switch to it
                    self.source_tabs.sources.push(target.clone());
                    self.source_tabs.select(self.source_tabs.sources.len() - 1);
                }
                self.view = View::Stories;
                self.dispatch(Action::LoadStories(target));
                self.update_status_bar();
            }
            Action::ToggleHelp => {
                self.help_overlay.toggle();
            }
            Action::EnterSearch => {
                self.command_bar.activate_search();
            }
            Action::EnterCommand => {
                self.command_bar.activate_command();
            }
            Action::SubmitInput(query) => {
                // Search was submitted - filter is already applied live
                self.story_list.filter = Some(query.clone());
                self.story_list.selected = 0;
                self.story_list.scroll_offset = 0;
            }
            Action::CancelInput => {
                self.command_bar.cancel();
                self.story_list.filter = None;
            }
            Action::SwitchSubreddit(name) => {
                self.source_tabs.add_subreddit(name);
                let source = self.source_tabs.active_source().clone();
                self.view = View::Stories;
                self.dispatch(Action::LoadStories(source));
                self.update_status_bar();
            }
            Action::LoadStories(source) => {
                self.story_list.handle_action(&action);
                let tx = self.action_tx.clone();
                let source = source.clone();
                tokio::spawn(async move {
                    let result = match &source {
                        Source::HackerNews(section) => {
                            let client = HnClient::new();
                            client.fetch_stories(*section).await
                        }
                        Source::Reddit(sub) => {
                            let client = RedditClient::new();
                            client.fetch_stories(sub).await
                        }
                    };
                    match result {
                        Ok(stories) => {
                            let _ = tx.send(Action::StoriesLoaded(source, stories));
                        }
                        Err(e) => {
                            let _ = tx.send(Action::StoriesError(source, e.to_string()));
                        }
                    }
                });
            }
            Action::StoriesLoaded(_, _) | Action::StoriesError(_, _) => {
                self.story_list.handle_action(&action);
                self.update_status_bar();
            }
            Action::CommentsLoaded(_) | Action::CommentsError(_) => {
                self.comment_tree.handle_action(&action);
            }
            Action::LoadComments(_) => {
                // Handled by OpenComments action
            }
            Action::Tick | Action::None => {}
        }
    }

    fn save_reading_progress(&self) {
        if let Some(filename) = &self.book_reader.current_filename {
            if self.book_reader.content.is_some() {
                pdf::save_progress(filename, self.book_reader.line_offset);
            }
        }
    }

    fn update_status_bar(&mut self) {
        self.status_bar.source = self.source_tabs.active_source().clone();
        self.status_bar.item_count = self.story_list.filtered_stories().len();
        self.status_bar.viewing_comments = self.view == View::Comments;
        self.status_bar.view = match self.view {
            View::Stories => crate::components::status_bar::ViewMode::Stories,
            View::Comments => crate::components::status_bar::ViewMode::Comments,
            View::Library => crate::components::status_bar::ViewMode::Library(self.book_list.books.len()),
            View::Reading => {
                let ch_title = self.book_reader.current_chapter_title().map(|s| s.to_string());
                crate::components::status_bar::ViewMode::Reading {
                    chapter: ch_title,
                    annotations: self.book_reader.annotations_visible,
                }
            }
        };
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        use ratatui::layout::{Constraint, Direction, Layout};

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1), // source tabs
                Constraint::Min(1),    // content area
                Constraint::Length(1), // status bar
                Constraint::Length(1), // command bar
            ])
            .split(frame.area());

        self.source_tabs.render(frame, chunks[0]);

        match self.view {
            View::Stories => self.story_list.render(frame, chunks[1]),
            View::Comments => self.comment_tree.render(frame, chunks[1]),
            View::Library => self.book_list.render(frame, chunks[1]),
            View::Reading => self.book_reader.render(frame, chunks[1]),
        }

        self.status_bar.render(frame, chunks[2]);
        self.command_bar.render(frame, chunks[3]);

        // Help overlay on top
        self.help_overlay.render(frame, frame.area());
    }
}

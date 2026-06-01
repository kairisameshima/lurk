use std::path::PathBuf;

use crate::api::types::{Comment, HnSection, Source, Story};
use crate::pdf::BookContent;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Action {
    Quit,
    NextItem,
    PrevItem,
    OpenComments,
    OpenLink,
    GoBack,
    CollapseComment,
    ExpandComment,
    ScrollUp(u16),
    ScrollDown(u16),
    NextSource,
    PrevSource,
    SelectHnSection(HnSection),
    ToggleHelp,
    EnterSearch,
    EnterCommand,
    SubmitInput(String),
    CancelInput,
    SwitchSubreddit(String),

    // Book/PDF actions
    OpenLibrary,
    LoadBook(PathBuf),
    BookLoaded(BookContent),
    BookError(String),
    ToggleChapterList,
    GoToChapter(usize), // chapter index
    ToggleAnnotations,

    // Async results
    LoadStories(Source),
    StoriesLoaded(Source, Vec<Story>),
    StoriesError(Source, String),
    LoadComments(Story),
    CommentsLoaded(Vec<Comment>),
    CommentsError(String),

    Tick,
    None,
}

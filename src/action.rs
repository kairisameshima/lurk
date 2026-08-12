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
    SetMinComments(Option<i64>),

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
    LoadMoreStories(Source, usize), // (source, zero-based page index)
    MoreStoriesLoaded(Source, Vec<Story>),
    LoadComments(Story),
    CommentsLoaded(Vec<Comment>),
    CommentsError(String),

    // RSS article body (fetched lazily when an RSS story is opened)
    ArticleLoaded(String),
    ArticleError(String),

    Tick,
    None,
}

use crate::api::types::{Comment, HnSection, Source, Story};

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

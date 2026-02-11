use ratatui::style::Color;

pub const DEFAULT_SUBREDDITS: &[&str] = &[
    "popular",
    "all",
    "bestofredditorupdates",
    "technology",
    "worldnews",
    "science",
    "askreddit",
];

pub const STORIES_PER_PAGE: usize = 30;
pub const HN_CONCURRENT_REQUESTS: usize = 20;
pub const COMMENT_DEPTH_LIMIT: usize = 10;
pub const TICK_RATE_MS: u64 = 250;

// Colors
pub const COLOR_ACCENT: Color = Color::Rgb(255, 153, 0); // HN orange
pub const COLOR_SCORE: Color = Color::Rgb(255, 153, 0);
pub const COLOR_AUTHOR: Color = Color::Rgb(130, 180, 255);
pub const COLOR_META: Color = Color::Rgb(120, 120, 120);
pub const COLOR_URL: Color = Color::Rgb(100, 150, 100);
pub const COLOR_SELECTED_BG: Color = Color::Rgb(40, 40, 50);
pub const COLOR_TAB_ACTIVE: Color = Color::Rgb(255, 153, 0);
pub const COLOR_TAB_INACTIVE: Color = Color::Rgb(100, 100, 100);
pub const COLOR_STATUS_BG: Color = Color::Rgb(30, 30, 40);
pub const COLOR_COMMENT_INDENT: Color = Color::Rgb(60, 60, 80);

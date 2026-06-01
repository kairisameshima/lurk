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

// Book reader colors (cargo build disguise)
pub const COLOR_WARNING: Color = Color::Rgb(229, 192, 123);
pub const COLOR_FILEPATH: Color = Color::Rgb(97, 175, 239);
pub const COLOR_PIPE: Color = Color::Rgb(80, 80, 90);
pub const COLOR_LINENUMBER: Color = Color::Rgb(140, 140, 150);
pub const COLOR_NOTE: Color = Color::Rgb(120, 120, 120);
pub const COLOR_COMPILING: Color = Color::Rgb(152, 195, 121);
pub const LIBRARY_DIRS: &[&str] = &["pdfs", "epubs"];

// Discworld glossary annotation colors
pub const COLOR_GLOSSARY: Color = Color::Rgb(198, 120, 221);  // purple highlight for glossary terms
pub const COLOR_ANNOTATION_BORDER: Color = Color::Rgb(198, 120, 221);
pub const COLOR_CATEGORY: Color = Color::Rgb(86, 182, 194);  // teal for category labels

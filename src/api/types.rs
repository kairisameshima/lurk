use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    HackerNews(HnSection),
    Reddit(String),
    Rss { name: String, feed_url: String },
}

impl Source {
    pub fn label(&self) -> String {
        match self {
            Source::HackerNews(section) => format!("HN: {}", section.label()),
            Source::Reddit(sub) => format!("r/{sub}"),
            Source::Rss { name, .. } => name.clone(),
        }
    }

    pub fn is_rss(&self) -> bool {
        matches!(self, Source::Rss { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HnSection {
    Top,
    New,
    Best,
    Ask,
    Show,
    Jobs,
    /// Most-discussed recent stories, sourced from the Algolia search API
    /// rather than a Firebase ranking endpoint.
    Active,
}

impl HnSection {
    pub fn label(&self) -> &str {
        match self {
            HnSection::Top => "Top",
            HnSection::New => "New",
            HnSection::Best => "Best",
            HnSection::Ask => "Ask",
            HnSection::Show => "Show",
            HnSection::Jobs => "Jobs",
            HnSection::Active => "Active",
        }
    }

    /// Firebase ranking endpoint for this section. `Active` has no Firebase
    /// equivalent — it is served by the Algolia search API instead.
    pub fn endpoint(&self) -> &str {
        match self {
            HnSection::Top => "topstories",
            HnSection::New => "newstories",
            HnSection::Best => "beststories",
            HnSection::Ask => "askstories",
            HnSection::Show => "showstories",
            HnSection::Jobs => "jobstories",
            HnSection::Active => "topstories",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Story {
    pub title: String,
    pub url: Option<String>,
    pub score: i64,
    pub author: String,
    pub comment_count: i64,
    pub created_at: i64,
    pub permalink: String,
    pub source: Source,
    pub source_id: String,
    pub body_text: Option<String>,
}

impl Story {
    pub fn display_url(&self) -> String {
        self.url
            .as_ref()
            .and_then(|u| url_domain(u))
            .unwrap_or_default()
    }

    pub fn time_ago(&self) -> String {
        let now = chrono::Utc::now().timestamp();
        let diff = now - self.created_at;
        if diff < 60 {
            format!("{diff}s ago")
        } else if diff < 3600 {
            format!("{}m ago", diff / 60)
        } else if diff < 86400 {
            format!("{}h ago", diff / 3600)
        } else {
            format!("{}d ago", diff / 86400)
        }
    }
}

fn url_domain(url: &str) -> Option<String> {
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let domain = without_scheme.split('/').next()?;
    let domain = domain.strip_prefix("www.").unwrap_or(domain);
    Some(domain.to_string())
}

#[derive(Debug, Clone)]
pub struct Comment {
    pub author: String,
    pub text: String,
    pub score: i64,
    pub created_at: i64,
    pub depth: usize,
    pub children: Vec<Comment>,
}

impl Comment {
    pub fn time_ago(&self) -> String {
        let now = chrono::Utc::now().timestamp();
        let diff = now - self.created_at;
        if diff < 60 {
            format!("{diff}s ago")
        } else if diff < 3600 {
            format!("{}m ago", diff / 60)
        } else if diff < 86400 {
            format!("{}h ago", diff / 3600)
        } else {
            format!("{}d ago", diff / 86400)
        }
    }
}

#[derive(Debug, Clone)]
pub struct FlatComment {
    pub author: String,
    pub text: String,
    pub score: i64,
    pub time_ago: String,
    pub depth: usize,
    pub collapsed: bool,
    pub descendant_count: usize,
}

pub fn flatten_comments(comments: &[Comment]) -> Vec<FlatComment> {
    let mut flat = Vec::new();
    for comment in comments {
        flatten_recursive(comment, &mut flat);
    }
    flat
}

fn count_descendants(comment: &Comment) -> usize {
    let mut count = 0;
    for child in &comment.children {
        count += 1 + count_descendants(child);
    }
    count
}

fn flatten_recursive(comment: &Comment, flat: &mut Vec<FlatComment>) {
    flat.push(FlatComment {
        author: comment.author.clone(),
        text: comment.text.clone(),
        score: comment.score,
        time_ago: comment.time_ago(),
        depth: comment.depth,
        collapsed: false,
        descendant_count: count_descendants(comment),
    });
    for child in &comment.children {
        flatten_recursive(child, flat);
    }
}

// HN API deserialization types

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct HnItem {
    pub id: Option<u64>,
    #[serde(default)]
    pub title: String,
    pub url: Option<String>,
    #[serde(default)]
    pub score: i64,
    #[serde(default, rename = "by")]
    pub author: String,
    #[serde(default, rename = "descendants")]
    pub comment_count: i64,
    #[serde(default, rename = "time")]
    pub created_at: i64,
    #[serde(default, rename = "kids")]
    pub children: Vec<u64>,
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "type")]
    pub item_type: String,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub dead: bool,
}

impl HnItem {
    pub fn to_story(self, section: HnSection) -> Story {
        let id = self.id.unwrap_or(0);
        let body_text = if self.text.is_empty() {
            None
        } else {
            let decoded = html_escape::decode_html_entities(&self.text).to_string();
            Some(strip_html(&decoded))
        };
        Story {
            title: self.title,
            url: self.url,
            score: self.score,
            author: self.author,
            comment_count: self.comment_count,
            created_at: self.created_at,
            permalink: format!("https://news.ycombinator.com/item?id={id}"),
            source: Source::HackerNews(section),
            source_id: id.to_string(),
            body_text,
        }
    }

    pub fn to_comment(self, depth: usize) -> Comment {
        let text = html_escape::decode_html_entities(&self.text).to_string();
        // Strip HTML tags for terminal display
        let text = strip_html(&text);
        Comment {
            author: self.author,
            text,
            score: self.score,
            created_at: self.created_at,
            depth,
            children: Vec::new(),
        }
    }
}

fn strip_html(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                // Add newline for <p> tags
                if result.ends_with('\n') {
                    continue;
                }
            }
            _ if !in_tag => result.push(ch),
            _ => {}
        }
    }
    result.trim().to_string()
}

// Algolia HN search API deserialization types (used by the Active section)

#[derive(Debug, Deserialize)]
pub struct AlgoliaResponse {
    pub hits: Vec<AlgoliaHit>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AlgoliaHit {
    #[serde(rename = "objectID")]
    pub object_id: String,
    pub title: Option<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub points: Option<i64>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub num_comments: Option<i64>,
    #[serde(default)]
    pub created_at_i: i64,
    pub story_text: Option<String>,
}

impl AlgoliaHit {
    pub fn to_story(self, section: HnSection) -> Story {
        let body_text = self
            .story_text
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| strip_html(&html_escape::decode_html_entities(s).to_string()));
        Story {
            title: self.title.unwrap_or_default(),
            url: self.url.filter(|u| !u.is_empty()),
            score: self.points.unwrap_or(0),
            author: self.author,
            comment_count: self.num_comments.unwrap_or(0),
            created_at: self.created_at_i,
            permalink: format!("https://news.ycombinator.com/item?id={}", self.object_id),
            source: Source::HackerNews(section),
            source_id: self.object_id,
            body_text,
        }
    }
}

// Reddit API deserialization types

#[derive(Debug, Deserialize)]
pub struct RedditListing {
    pub data: RedditListingData,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct RedditListingData {
    pub children: Vec<RedditChild>,
    pub after: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RedditChild {
    pub kind: String,
    pub data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct RedditPost {
    pub title: String,
    pub url: Option<String>,
    pub score: i64,
    pub author: String,
    pub num_comments: i64,
    pub created_utc: f64,
    pub permalink: String,
    pub id: String,
    pub subreddit: String,
    pub selftext: Option<String>,
    #[serde(default)]
    pub is_self: bool,
}

impl RedditPost {
    pub fn to_story(self) -> Story {
        let sub = self.subreddit.clone();
        let body_text = self
            .selftext
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| html_escape::decode_html_entities(s).to_string());
        Story {
            title: html_escape::decode_html_entities(&self.title).to_string(),
            url: if self.is_self {
                None
            } else {
                self.url.clone()
            },
            score: self.score,
            author: self.author,
            comment_count: self.num_comments,
            created_at: self.created_utc as i64,
            permalink: format!("https://www.reddit.com{}", self.permalink),
            source: Source::Reddit(sub),
            source_id: self.id,
            body_text,
        }
    }
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct RedditComment {
    pub author: Option<String>,
    pub body: Option<String>,
    pub score: Option<i64>,
    pub created_utc: Option<f64>,
    pub replies: Option<serde_json::Value>,
    pub id: Option<String>,
}

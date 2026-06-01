use std::env;
use std::fs;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use color_eyre::eyre::{eyre, Result};
use rquest::Client;
use rquest_util::Emulation;
use serde::Deserialize;
use tokio::sync::Mutex;

use super::types::{Comment, RedditComment, RedditListing, Story};
use crate::config::COMMENT_DEPTH_LIMIT;

// Reddit blocks unauthenticated access to the public *.json endpoints with a
// "blocked by network security" / "whoa there, pardner!" page regardless of TLS
// fingerprint, so we authenticate via application-only OAuth (installed-app
// grant). Token requests go to www.reddit.com; data requests go to
// oauth.reddit.com. Reddit requires a unique, descriptive User-Agent for API
// access — a generic or browser UA gets the request blocked.
const USER_AGENT: &str = "macos:lurk:v0.1.0 (terminal news reader)";
const TOKEN_URL: &str = "https://www.reddit.com/api/v1/access_token";
const OAUTH_BASE: &str = "https://oauth.reddit.com";

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

struct CachedToken {
    token: String,
    expires_at: Instant,
}

fn token_cache() -> &'static Mutex<Option<CachedToken>> {
    static CACHE: OnceLock<Mutex<Option<CachedToken>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Reads the Reddit installed-app client ID from `LURK_REDDIT_CLIENT_ID`, falling
/// back to `~/.config/lurk/reddit_client_id`. Returns a setup-guidance error when
/// neither is present so the failure is actionable in the UI.
fn client_id() -> Result<String> {
    if let Ok(id) = env::var("LURK_REDDIT_CLIENT_ID") {
        let id = id.trim().to_string();
        if !id.is_empty() {
            return Ok(id);
        }
    }

    if let Some(home) = env::var_os("HOME") {
        let path = std::path::Path::new(&home).join(".config/lurk/reddit_client_id");
        if let Ok(contents) = fs::read_to_string(&path) {
            let id = contents.trim().to_string();
            if !id.is_empty() {
                return Ok(id);
            }
        }
    }

    Err(eyre!(
        "Reddit not configured. Create an installed app at \
         https://www.reddit.com/prefs/apps and set LURK_REDDIT_CLIENT_ID \
         (or write the client ID to ~/.config/lurk/reddit_client_id)."
    ))
}

pub struct RedditClient {
    client: Client,
}

impl RedditClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .emulation(Emulation::Chrome136)
                .user_agent(USER_AGENT)
                .build()
                .expect("failed to build rquest client"),
        }
    }

    /// Returns a valid bearer token, reusing the process-wide cached token until
    /// it nears expiry. Application-only tokens carry no refresh token, so we
    /// simply request a fresh one when the cache is empty or stale.
    async fn access_token(&self) -> Result<String> {
        let mut cache = token_cache().lock().await;
        if let Some(cached) = cache.as_ref() {
            if cached.expires_at > Instant::now() {
                return Ok(cached.token.clone());
            }
        }

        let id = client_id()?;
        let resp = self
            .client
            .post(TOKEN_URL)
            .basic_auth(id, Some(""))
            .form(&[
                (
                    "grant_type",
                    "https://oauth.reddit.com/grants/installed_client",
                ),
                ("device_id", "DO_NOT_TRACK_THIS_DEVICE"),
            ])
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            let hint = if body.contains("blocked") || body.contains("whoa there") {
                " (Reddit blocked the token request — verify the client ID and that the app type is \"installed app\".)"
            } else {
                ""
            };
            return Err(eyre!("Reddit auth failed: HTTP {status}{hint}"));
        }

        let token: TokenResponse = resp.json().await?;
        let expires_at = Instant::now() + Duration::from_secs(token.expires_in.saturating_sub(60));
        *cache = Some(CachedToken {
            token: token.access_token.clone(),
            expires_at,
        });

        Ok(token.access_token)
    }

    pub async fn fetch_stories(&self, subreddit: &str) -> Result<Vec<Story>> {
        let token = self.access_token().await?;
        let url = format!("{OAUTH_BASE}/r/{subreddit}/hot?limit=30&raw_json=1");
        let listing: RedditListing = self
            .client
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .json()
            .await?;

        let stories: Vec<Story> = listing
            .data
            .children
            .into_iter()
            .filter(|child| child.kind == "t3")
            .filter_map(|child| {
                let post: super::types::RedditPost = serde_json::from_value(child.data).ok()?;
                Some(post.to_story())
            })
            .collect();

        Ok(stories)
    }

    pub async fn fetch_comments(&self, permalink: &str) -> Result<Vec<Comment>> {
        let token = self.access_token().await?;
        // permalink is a site-relative path like /r/rust/comments/abc/title/.
        let path = permalink
            .strip_prefix("https://www.reddit.com")
            .or_else(|| permalink.strip_prefix("https://oauth.reddit.com"))
            .unwrap_or(permalink);
        let path = path.trim_end_matches('/');
        let url = format!("{OAUTH_BASE}{path}?raw_json=1");

        let resp: Vec<RedditListing> = self
            .client
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .json()
            .await?;

        if resp.len() < 2 {
            return Ok(Vec::new());
        }

        let comments = parse_reddit_comments(&resp[1].data.children, 0);
        Ok(comments)
    }
}

fn parse_reddit_comments(children: &[super::types::RedditChild], depth: usize) -> Vec<Comment> {
    if depth > COMMENT_DEPTH_LIMIT {
        return Vec::new();
    }

    children
        .iter()
        .filter(|child| child.kind == "t1")
        .filter_map(|child| {
            let rc: RedditComment = serde_json::from_value(child.data.clone()).ok()?;
            let author = rc.author.unwrap_or_else(|| "[deleted]".to_string());
            let body = rc.body.unwrap_or_default();
            let text = html_escape::decode_html_entities(&body).to_string();
            let score = rc.score.unwrap_or(0);
            let created_at = rc.created_utc.unwrap_or(0.0) as i64;

            let child_comments = if let Some(replies) = rc.replies {
                if let Ok(listing) = serde_json::from_value::<RedditListing>(replies) {
                    parse_reddit_comments(&listing.data.children, depth + 1)
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            Some(Comment {
                author,
                text,
                score,
                created_at,
                depth,
                children: child_comments,
            })
        })
        .collect()
}

use color_eyre::Result;
use reqwest::Client;

use super::types::{Comment, RedditComment, RedditListing, Story};
use crate::config::COMMENT_DEPTH_LIMIT;

pub struct RedditClient {
    client: Client,
}

impl RedditClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("lurk-terminal-browser/0.1 (terminal news reader)")
                .build()
                .expect("failed to build reqwest client"),
        }
    }

    pub async fn fetch_stories(&self, subreddit: &str) -> Result<Vec<Story>> {
        let url = format!("https://www.reddit.com/r/{subreddit}/hot.json?limit=30");
        let listing: RedditListing = self.client.get(&url).send().await?.json().await?;

        let stories: Vec<Story> = listing
            .data
            .children
            .into_iter()
            .filter(|child| child.kind == "t3")
            .filter_map(|child| {
                let post: super::types::RedditPost =
                    serde_json::from_value(child.data).ok()?;
                Some(post.to_story())
            })
            .collect();

        Ok(stories)
    }

    pub async fn fetch_comments(&self, permalink: &str) -> Result<Vec<Comment>> {
        let url = format!("{permalink}.json");
        let url = if url.starts_with("https://") {
            url
        } else {
            format!("https://www.reddit.com{url}")
        };

        let resp: Vec<RedditListing> = self.client.get(&url).send().await?.json().await?;

        if resp.len() < 2 {
            return Ok(Vec::new());
        }

        let comments = parse_reddit_comments(&resp[1].data.children, 0);
        Ok(comments)
    }
}

fn parse_reddit_comments(
    children: &[super::types::RedditChild],
    depth: usize,
) -> Vec<Comment> {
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

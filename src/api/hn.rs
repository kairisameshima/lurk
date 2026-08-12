use chrono::Utc;
use color_eyre::Result;
use futures::stream::{self, StreamExt};
use reqwest::Client;

use super::types::{AlgoliaResponse, Comment, HnItem, HnSection, Story};
use crate::config::{
    COMMENT_DEPTH_LIMIT, HN_ACTIVE_MIN_COMMENTS, HN_ACTIVE_POOL, HN_CONCURRENT_REQUESTS,
    HN_DISCUSSED_WINDOW_SECS, STORIES_PER_PAGE,
};

const BASE_URL: &str = "https://hacker-news.firebaseio.com/v0";
const ALGOLIA_URL: &str = "https://hn.algolia.com/api/v1";

pub struct HnClient {
    client: Client,
}

impl HnClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Fetch one page of stories (`page` is zero-based, `STORIES_PER_PAGE` each).
    pub async fn fetch_stories(&self, section: HnSection, page: usize) -> Result<Vec<Story>> {
        match section {
            HnSection::Active => self.fetch_discussed(section, page).await,
            _ => self.fetch_firebase(section, page).await,
        }
    }

    /// Recent stories with real discussion, via the Algolia search API. Algolia
    /// only filters numerically on `created_at_i`, so we pull a recency-filtered
    /// pool (ranked by popularity), then keep stories above the comment floor and
    /// sort them by comment count. The qualifying set is small and stable within
    /// a session, so we just slice it for the requested page.
    async fn fetch_discussed(&self, section: HnSection, page: usize) -> Result<Vec<Story>> {
        let since = Utc::now().timestamp() - HN_DISCUSSED_WINDOW_SECS;
        let url = format!(
            "{ALGOLIA_URL}/search?tags=story&numericFilters=created_at_i>{since}&hitsPerPage={HN_ACTIVE_POOL}"
        );
        let resp: AlgoliaResponse = self.client.get(&url).send().await?.json().await?;
        let mut stories: Vec<Story> = resp
            .hits
            .into_iter()
            .map(|hit| hit.to_story(section))
            .filter(|story| story.comment_count > HN_ACTIVE_MIN_COMMENTS)
            .collect();
        stories.sort_by(|a, b| b.comment_count.cmp(&a.comment_count));
        Ok(stories
            .into_iter()
            .skip(page * STORIES_PER_PAGE)
            .take(STORIES_PER_PAGE)
            .collect())
    }

    async fn fetch_firebase(&self, section: HnSection, page: usize) -> Result<Vec<Story>> {
        let url = format!("{BASE_URL}/{}.json", section.endpoint());
        let ids: Vec<u64> = self.client.get(&url).send().await?.json().await?;
        let ids: Vec<u64> = ids
            .into_iter()
            .skip(page * STORIES_PER_PAGE)
            .take(STORIES_PER_PAGE)
            .collect();

        let stories: Vec<Option<Story>> = stream::iter(ids)
            .map(|id| {
                let client = &self.client;
                async move {
                    let url = format!("{BASE_URL}/item/{id}.json");
                    let item: HnItem = match client.get(&url).send().await {
                        Ok(resp) => match resp.json().await {
                            Ok(item) => item,
                            Err(_) => return None,
                        },
                        Err(_) => return None,
                    };
                    if item.deleted || item.dead {
                        return None;
                    }
                    Some(item.to_story(section))
                }
            })
            .buffer_unordered(HN_CONCURRENT_REQUESTS)
            .collect()
            .await;

        Ok(stories.into_iter().flatten().collect())
    }

    pub async fn fetch_comments(&self, story_id: &str) -> Result<Vec<Comment>> {
        let id: u64 = story_id.parse()?;
        let url = format!("{BASE_URL}/item/{id}.json");
        let item: HnItem = self.client.get(&url).send().await?.json().await?;
        let mut comments = Vec::new();
        for kid_id in &item.children {
            if let Some(comment) = self.fetch_comment_tree(*kid_id, 0).await {
                comments.push(comment);
            }
        }
        Ok(comments)
    }

    fn fetch_comment_tree(
        &self,
        id: u64,
        depth: usize,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<Comment>> + Send + '_>> {
        Box::pin(async move {
            if depth > COMMENT_DEPTH_LIMIT {
                return None;
            }
            let url = format!("{BASE_URL}/item/{id}.json");
            let item: HnItem = match self.client.get(&url).send().await {
                Ok(resp) => match resp.json().await {
                    Ok(item) => item,
                    Err(_) => return None,
                },
                Err(_) => return None,
            };
            if item.deleted || item.dead || item.text.is_empty() {
                return None;
            }

            let kid_ids = item.children.clone();
            let mut comment = item.to_comment(depth);

            let mut children = Vec::new();
            for kid_id in kid_ids {
                if let Some(child) = self.fetch_comment_tree(kid_id, depth + 1).await {
                    children.push(child);
                }
            }
            comment.children = children;
            Some(comment)
        })
    }
}

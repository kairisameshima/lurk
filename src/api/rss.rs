use color_eyre::eyre::{eyre, Result};
use dom_smoothie::{Article, Readability};
use feed_rs::parser;
use rquest::Client;
use rquest_util::Emulation;

use super::types::{Source, Story};

// RSS feeds give us only the headline + dek, so the article body is fetched
// lazily from the article page when a story is opened (see fetch_article).
// Chrome emulation keeps us past the bot checks some publisher sites run.
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
    AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36";

pub struct RssClient {
    client: Client,
}

impl RssClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .emulation(Emulation::Chrome136)
                .user_agent(USER_AGENT)
                // Publisher feed/article URLs commonly 301 (e.g. kotaku.com/rss);
                // rquest does not follow redirects unless asked.
                .redirect(rquest::redirect::Policy::limited(10))
                .build()
                .expect("failed to build rquest client"),
        }
    }

    pub async fn fetch_stories(&self, name: &str, feed_url: &str) -> Result<Vec<Story>> {
        let bytes = self.client.get(feed_url).send().await?.bytes().await?;
        let feed = parser::parse(&bytes[..])?;

        let stories = feed
            .entries
            .into_iter()
            .filter_map(|entry| {
                let title = entry.title.map(|t| t.content)?;
                let link = entry.links.into_iter().find_map(|l| {
                    if l.rel.as_deref() == Some("self") {
                        None
                    } else {
                        Some(l.href)
                    }
                })?;
                let author = entry
                    .authors
                    .into_iter()
                    .find(|p| !p.name.is_empty())
                    .map(|p| p.name)
                    .unwrap_or_else(|| name.to_string());
                let created_at = entry
                    .published
                    .or(entry.updated)
                    .map(|d| d.timestamp())
                    .unwrap_or(0);

                Some(Story {
                    title,
                    url: Some(link.clone()),
                    score: 0,
                    author,
                    comment_count: 0,
                    created_at,
                    permalink: link.clone(),
                    source: Source::Rss {
                        name: name.to_string(),
                        feed_url: feed_url.to_string(),
                    },
                    source_id: if entry.id.is_empty() { link } else { entry.id },
                    body_text: None,
                })
            })
            .collect();

        Ok(stories)
    }

    /// Fetches an article page and extracts the readable body text. The feed
    /// itself carries only the dek, so this is what makes an article readable.
    pub async fn fetch_article(&self, url: &str) -> Result<String> {
        let html = self.client.get(url).send().await?.text().await?;
        let mut readability = Readability::new(html.as_str(), Some(url), None)
            .map_err(|e| eyre!("failed to parse article: {e}"))?;
        let article: Article = readability
            .parse()
            .map_err(|e| eyre!("failed to extract article: {e}"))?;

        let body = article.text_content.trim().to_string();
        if body.is_empty() {
            return Err(eyre!("no readable article body found"));
        }
        Ok(body)
    }
}

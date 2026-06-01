// Standalone verification of the Reddit application-only OAuth flow.
// Run: LURK_REDDIT_CLIENT_ID=<your_client_id> cargo run --example repro_reddit
use color_eyre::eyre::{eyre, Result};
use rquest::Client;
use rquest_util::Emulation;
use serde::Deserialize;

const USER_AGENT: &str = "macos:lurk:v0.1.0 (terminal news reader)";

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let id = std::env::var("LURK_REDDIT_CLIENT_ID")
        .map_err(|_| eyre!("set LURK_REDDIT_CLIENT_ID=<client_id> before running"))?;

    let client = Client::builder()
        .emulation(Emulation::Chrome136)
        .user_agent(USER_AGENT)
        .build()?;

    // 1. Token
    let resp = client
        .post("https://www.reddit.com/api/v1/access_token")
        .basic_auth(id.trim(), Some(""))
        .form(&[
            ("grant_type", "https://oauth.reddit.com/grants/installed_client"),
            ("device_id", "DO_NOT_TRACK_THIS_DEVICE"),
        ])
        .send()
        .await?;
    let status = resp.status();
    println!("TOKEN REQUEST: {status}");
    if !status.is_success() {
        let b = resp.text().await.unwrap_or_default();
        println!("TOKEN FAILED body (first 300): {}", &b.chars().take(300).collect::<String>());
        return Ok(());
    }
    let token: TokenResponse = resp.json().await?;
    println!("TOKEN OK (expires_in={}s)", token.expires_in);

    // 2. Data
    let r = client
        .get("https://oauth.reddit.com/r/rust/hot?limit=3&raw_json=1")
        .bearer_auth(&token.access_token)
        .send()
        .await?;
    println!("DATA REQUEST: {}", r.status());
    let body = r.text().await?;
    let json = body.trim_start().starts_with('{');
    println!("DATA json={json} len={}", body.len());
    if json {
        for chunk in body.split("\"title\": \"").skip(1).take(3) {
            let title: String = chunk.chars().take_while(|&c| c != '"').collect();
            println!("  • {title}");
        }
    } else {
        println!("DATA body (first 300): {}", &body.chars().take(300).collect::<String>());
    }
    Ok(())
}

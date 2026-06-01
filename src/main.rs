mod action;
mod api;
mod app;
mod components;
mod config;
mod event;
mod glossary;
mod pdf;
mod tui;

use std::io::IsTerminal;

use color_eyre::Result;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    if !std::io::stdin().is_terminal() {
        eprintln!("lurk: must be run in an interactive terminal");
        std::process::exit(1);
    }

    let mut app = app::App::new();
    app.run().await?;
    Ok(())
}

# lurk

A terminal reader for the things worth reading slowly. `lurk` pulls Hacker News and Reddit into a TUI, and — when the feed gets exhausting — lets you close the tabs and open a book instead. Local EPUBs and PDFs sit in the same interface as the front page, complete with a chapter list, glossary annotations, and a distraction-free reading view.

Built in Rust on [`ratatui`](https://ratatui.rs) + [`crossterm`](https://github.com/crossterm-rs/crossterm), async over `tokio`.

## Features

- **Hacker News** — Top, New, Best, Ask, Show, and Jobs, with a threaded, collapsible comment tree.
- **Reddit** — browse default subreddits or jump to any subreddit with `:sub <name>`.
- **Library** — drop EPUBs in `epubs/` and PDFs in `pdfs/`; read them in-terminal with chapter navigation.
- **Glossary annotations** — highlight defined terms inline while reading.
- **Search & filter** — narrow the current story list with `/`.
- **Open in browser** — hand any link off to your real browser with `o`.

## Install

```bash
git clone git@github.com:kairisameshima/cli_reader.git
cd cli_reader
cargo run --release
```

`lurk` must run in an interactive terminal.

## Library

Books are read from two directories at the repo root:

```
epubs/   # .epub files
pdfs/    # .pdf files
```

Press `:build` (or `b` from the library view) to scan and open the library.

## Keybindings

| Key | Action |
|-----|--------|
| `j` / `↓` | Next item |
| `k` / `↑` | Previous item |
| `Enter` | Open comments |
| `o` | Open link in browser |
| `h` / `←` | Collapse comment tree |
| `l` / `→` | Expand comment tree |
| `Tab` / `Shift+Tab` | Next / previous source |
| `1`–`6` | HN section (Top / New / Best / Ask / Show / Jobs) |
| `/` | Search / filter stories |
| `:sub <name>` | Switch to a subreddit |
| `:build` | Open the PDF/EPUB library |
| `c` | Chapter list (in reader) |
| `a` | Toggle glossary annotations (in reader) |
| `Esc` | Go back |
| `?` | Toggle help |
| `q` | Quit |

## License

Personal project — not yet licensed for redistribution.

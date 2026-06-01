# Disguised PDF Book Reader

## Context

The app (`lurk`) is a TUI that disguises leisure browsing (HN/Reddit) as work. The user wants to extend this to reading PDF books in the terminal, disguised as compiler/build output so it looks like they're working. PDFs live in `pdfs/`.

## Disguise Strategy: Cargo Build Output

Book text is rendered as Rust `cargo build` warnings. Each paragraph becomes a compiler warning block:

```
   Compiling project-utils v0.14.2
     warning: unused variable `ctx`
      --> src/engine/processor.rs:142:9
       |
   142 |     Actual book text flows here, wrapped to terminal width.
   143 |     It looks like source code referenced in the warning.
       |
       = note: `#[warn(unused_variables)]` on by default
```

This works because: compiler output is naturally text-heavy, nobody questions walls of warnings, and scrolling through build output is normal developer behavior.

The **book list** (library) is disguised as `Compiling crate-name v0.x.y` lines -- selecting one "compiles" (opens) it.

## New Files

### 1. `src/pdf.rs` -- PDF extraction module

```rust
pub struct BookEntry {
    pub filename: String,
    pub path: PathBuf,
    pub title: String,  // cleaned from filename
}

pub struct BookContent {
    pub title: String,
    pub paragraphs: Vec<String>,  // split on double-newlines
}

pub fn scan_library(dir: &Path) -> Vec<BookEntry>  // lists pdfs/ dir
pub fn extract_book(path: &Path) -> Result<BookContent>  // pdf_extract::extract_text + paragraph split
```

Extraction runs on `tokio::task::spawn_blocking` since it's CPU-bound.

### 2. `src/components/book_list.rs` -- Library picker (disguised as crate compilation)

- Lists PDFs as `Compiling {fake-crate-name} v0.x.y` lines
- j/k to select, Enter to open, Esc to go back to Stories
- Follows `StoryList` patterns (selected index, scroll_offset, Component trait)

### 3. `src/components/book_reader.rs` -- Reading view (disguised as build warnings)

- Takes `BookContent.paragraphs` and renders each as a fake warning block
- Deterministic fake file paths/warning types seeded from paragraph index (consistent on re-reads)
- Colors: yellow for `warning:`, cyan for file paths, dim gray for pipes `|`, white for book text
- Continuous scroll via `line_offset` (same pattern as `CommentTree`)
- j/k for line scroll, mouse wheel, PageUp/PageDown/Ctrl+u/Ctrl+d for page scroll
- Caches rendered lines, invalidates on terminal width change

Fake path generator constants:
- Modules: `core`, `engine`, `handler`, `service`, `utils`, `config`, `pipeline`, `middleware`
- Files: `processor.rs`, `manager.rs`, `builder.rs`, `context.rs`, `resolver.rs`, `validator.rs`
- Warnings: `unused variable`, `unreachable pattern`, `unused import`, `dead code`

## Modified Files

### 4. `Cargo.toml` -- Add dependency
```toml
pdf-extract = "0.7"
```

### 5. `src/main.rs` -- Add module declaration
```rust
mod pdf;
```

### 6. `src/action.rs` -- New action variants
```rust
OpenLibrary,
LoadBook(PathBuf),
BookLoaded(BookContent),
BookError(String),
```

### 7. `src/app.rs` -- Central integration (heaviest changes)

- Add `View::Library` and `View::Reading` to the View enum
- Add `book_list: BookList` and `book_reader: BookReader` fields to `App`
- In `App::new()`: scan `pdfs/` directory, initialize `BookList`
- Key binding: `b` in normal mode -> `Action::OpenLibrary`
- Command: `:build` or `:make` -> `Action::OpenLibrary` (fits disguise)
- `handle_action` new match arms:
  - `OpenLibrary` -> switch to `View::Library`
  - `LoadBook(path)` -> spawn_blocking extraction, send `BookLoaded`/`BookError`
  - `BookLoaded` -> pass to book_reader, switch to `View::Reading`
  - `GoBack` extended: Reading->Library, Library->Stories
- `render()` new match arms for Library and Reading views
- Route `NextItem`/`PrevItem`/`ScrollUp`/`ScrollDown` to active book component when in Library/Reading view

### 8. `src/components/mod.rs` -- Register new modules
```rust
pub mod book_list;
pub mod book_reader;
```

### 9. `src/config.rs` -- New color constants
```rust
pub const COLOR_WARNING: Color = Color::Rgb(229, 192, 123);  // yellow
pub const COLOR_FILEPATH: Color = Color::Rgb(97, 175, 239);   // cyan
pub const COLOR_PIPE: Color = Color::Rgb(80, 80, 90);         // dim gray
pub const COLOR_LINENUMBER: Color = Color::Rgb(140, 140, 150); // dim white
pub const COLOR_NOTE: Color = Color::Rgb(120, 120, 120);       // gray
pub const COLOR_COMPILING: Color = Color::Rgb(152, 195, 121);  // green
pub const PDFS_DIR: &str = "pdfs";
```

### 10. `src/components/status_bar.rs` -- New view context
- Library view: `"cargo build | {n} crates"` with keys `"j/k:nav  Enter:compile  Esc:back  q:quit"`
- Reading view: `"cargo build --release | warnings"` with keys `"j/k:scroll  Esc:back  q:quit"`

### 11. `src/components/help_overlay.rs` -- Add `b` binding
```rust
("b", "Build output (library)"),
```

## Navigation Flow

```
Stories ──[b or :build]──> Library ──[Enter]──> Reading
Stories <──[Esc]────────── Library <──[Esc]──── Reading
```

## Implementation Order

1. Add `pdf-extract` to Cargo.toml, verify it compiles
2. Create `src/pdf.rs` with scan + extract functions
3. Add new Action variants to `src/action.rs`
4. Create `src/components/book_list.rs`
5. Create `src/components/book_reader.rs` (the disguise rendering engine)
6. Wire everything in `src/app.rs` (views, keybindings, action dispatch, rendering)
7. Update `src/config.rs`, `src/components/mod.rs`, `src/main.rs`
8. Update `src/components/status_bar.rs` and `src/components/help_overlay.rs`
9. Polish: test with "Project Mary Hail.pdf", tune text wrapping and warning variety

## Verification

1. `cargo build` -- compiles without errors
2. `cargo run` -- app starts, press `b` -> library view shows the PDF as a fake crate
3. Enter on the PDF -> loading spinner disguised as "Compiling...", then warning-formatted text appears
4. j/k scrolls smoothly, mouse wheel works, Esc goes back through Library to Stories
5. At a glance, the output looks like real `cargo build` warnings
6. `:build` command from stories view also opens library

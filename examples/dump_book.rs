// Debug helper: dump extracted paragraph stats for a book file.
// Usage: cargo run --example dump_book -- <path-to-epub-or-pdf>

#[path = "../src/pdf.rs"]
mod pdf;

fn main() {
    let path = std::env::args().nth(1).expect("usage: dump_book <path>");
    let content = pdf::extract_book(std::path::Path::new(&path)).expect("extract failed");
    println!("title: {}", content.title);
    println!("paragraphs: {}", content.paragraphs.len());
    println!("chapters: {}", content.chapters.len());
    let mut lens: Vec<usize> = content.paragraphs.iter().map(|p| p.len()).collect();
    lens.sort_unstable();
    println!(
        "para len min/median/p90/max: {}/{}/{}/{}",
        lens.first().unwrap_or(&0),
        lens.get(lens.len() / 2).unwrap_or(&0),
        lens.get(lens.len() * 9 / 10).unwrap_or(&0),
        lens.last().unwrap_or(&0)
    );
    for (i, p) in content.paragraphs.iter().enumerate().take(8) {
        let preview: String = p.chars().take(120).collect();
        println!("[{i}] ({} chars) {preview}", p.len());
    }
}

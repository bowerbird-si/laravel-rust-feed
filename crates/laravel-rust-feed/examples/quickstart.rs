//! Build one feed and render it as RSS 2.0, Atom 1.0, and JSON Feed 1.1.

use laravel_rust_feed::{Feed, FeedAuthor, FeedError, FeedFormat, FeedItem, FeedTimestamp};

fn main() -> Result<(), FeedError> {
    let published = FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0)?;
    let entry = FeedItem::new(
        "https://example.com/updates/first",
        "First update",
        "https://example.com/updates/first",
    )
    .with_summary("The first news update.")
    .with_content_text("Welcome to our news feed.")
    .with_published(published);
    let feed = Feed::new("News", "https://example.com", "Updates from the site.")
        .with_author(FeedAuthor::new("Editorial team"))
        .add_item(entry);

    for format in [FeedFormat::Rss, FeedFormat::Atom, FeedFormat::Json] {
        println!("{}\n{}\n", format.content_type(), feed.render(format)?);
    }
    Ok(())
}

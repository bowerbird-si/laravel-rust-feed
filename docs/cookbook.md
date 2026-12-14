# Cookbook

Attach podcast or media enclosures, include HTML content and categories, customize HTTP `Cache-Control` headers, and render feeds without Laravel.

## Add HTML content, categories, and enclosures

Attach `FeedEnclosure` media files, tags, and HTML bodies to a `FeedItem`. In RSS 2.0, HTML is emitted in `<content:encoded>` and the first enclosure is emitted as `<enclosure>` for validator compatibility; Atom and JSON Feed emit all enclosures and attachments.

```rust
use laravel_rust_feed::{
    Feed, FeedAuthor, FeedEnclosure, FeedError, FeedItem, FeedTimestamp,
};

fn build_podcast_feed() -> Result<Feed, FeedError> {
    let published = FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0)?;
    let episode = FeedItem::new(
        "tag:example.com,2026:episode-1",
        "Episode 1: Launch",
        "https://example.com/episodes/1",
    )
    .with_summary("An overview of the release.")
    .with_content_html("<p>Full episode notes.</p>")
    .with_published(published)
    .with_category("releases")
    .with_enclosure(FeedEnclosure::new(
        "https://example.com/media/episode-1.mp3",
        12_345_678,
        "audio/mpeg",
    ));

    Ok(Feed::new("Podcast", "https://example.com", "Weekly audio updates.")
        .with_self_url("https://example.com/feed.xml")
        .with_author(
            FeedAuthor::new("Editorial team")
                .with_url("https://example.com/team"),
        )
        .add_item(episode))
}
```

## Customize HTTP cache headers

Use `to_response_with_cache_control` when a feed updates frequently or sits behind a CDN with a custom caching policy:

```rust
use laravel::http::Response;
use laravel_rust_feed::{Feed, FeedError, FeedFormat};

fn serve_short_lived(feed: &Feed) -> Result<Response, FeedError> {
    feed.to_response_with_cache_control(FeedFormat::Atom, "public, max-age=300")
}
```

## Use without Laravel for Rust

Disable default features for static-site generators, CLI tools, or custom web frameworks:

```shellscript
cargo add laravel-rust-feed --no-default-features
```

Call `feed.render_rss()`, `feed.render_atom()`, or `feed.render_json()` directly to get the rendered UTF-8 string.

//! Serve the same entries at /feed.xml, /atom.xml, and /feed.json with Laravel.

use std::process::ExitCode;
use std::sync::Arc;

use laravel::Application;
use laravel::http::{Response, StatusCode};
use laravel_rust_feed::{Feed, FeedAuthor, FeedError, FeedFormat, FeedItem, FeedTimestamp};

fn main() -> ExitCode {
    let feed = match feed() {
        Ok(feed) => Arc::new(feed),
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    Application::configure()
        .with_routing(move |routing, _| {
            routing.routes(move |routes| {
                for (path, format) in [
                    ("/feed.xml", FeedFormat::Rss),
                    ("/atom.xml", FeedFormat::Atom),
                    ("/feed.json", FeedFormat::Json),
                ] {
                    let feed = Arc::new(
                        (*feed)
                            .clone()
                            .with_self_url(format!("https://example.com{path}")),
                    );
                    routes.get(path, move || {
                        let feed = Arc::clone(&feed);
                        async move { serve(&feed, format) }
                    });
                }
            });
        })
        .run()
}

fn feed() -> Result<Feed, FeedError> {
    Ok(Feed::new("News", "https://example.com", "Updates from the site.")
        .with_author(FeedAuthor::new("Editorial team"))
        .add_item(
            FeedItem::new(
                "tag:example.com,2026:first",
                "First update",
                "https://example.com/first",
            )
            .with_content_text("Welcome to our news feed.")
            .with_published(FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0)?),
        ))
}

fn serve(feed: &Feed, format: FeedFormat) -> Result<Response, StatusCode> {
    feed.to_response(format).map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

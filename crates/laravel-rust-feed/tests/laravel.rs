//! Exercise feed responses through Laravel's application router.
#![cfg(feature = "laravel")]

use std::error::Error;
use std::sync::Arc;

use http_body_util::BodyExt as _;
use laravel::Application;
use laravel::axum::{Router, body::Body, http::Request, response::Response};
use laravel::config::Env;
use laravel::http::StatusCode;
use laravel_rust_feed::{Feed, FeedAuthor, FeedError, FeedFormat, FeedItem, FeedTimestamp};
use roxmltree::Document;
use serde_json::Value;
use tower::ServiceExt as _;

const ATOM: &str = "http://www.w3.org/2005/Atom";

fn feed() -> Result<Feed, FeedError> {
    Ok(Feed::new("News", "https://example.com", "Updates from the site.")
        .with_author(FeedAuthor::new("Editorial team"))
        .add_item(
            FeedItem::new(
                "tag:example.com,2026:first",
                "First post",
                "https://example.com/first",
            )
            .with_published(FeedTimestamp::from_unix_secs(0)?)
            .with_content_text("First update"),
        ))
}

async fn get(router: &Router, path: &str) -> Result<Response, Box<dyn Error>> {
    Ok(router
        .clone()
        .oneshot(Request::builder().uri(path).body(Body::empty())?)
        .await?)
}

#[tokio::test]
async fn router_serves_all_formats_with_exact_headers_and_bodies() -> Result<(), Box<dyn Error>> {
    let model = feed()?;
    let app_model = Arc::new(model.clone());
    let router = Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing")]))
        .with_routing(move |routing, _| {
            routing.routes(move |routes| {
                for (path, render) in [
                    ("/feed.xml", Feed::to_rss_response as fn(&Feed) -> _),
                    ("/atom.xml", Feed::to_atom_response),
                    ("/feed.json", Feed::to_json_response),
                    ("/uncached.json", |feed: &Feed| {
                        feed.to_response_with_cache_control(FeedFormat::Json, "private, no-store")
                    }),
                ] {
                    let app_model = Arc::clone(&app_model);
                    routes.get(path, move || {
                        let app_model = Arc::clone(&app_model);
                        async move { render(&app_model).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR) }
                    });
                }
            });
        })
        .try_create()?
        .into_router();

    for (path, format, content_type, cache_control) in [
        (
            "/feed.xml",
            FeedFormat::Rss,
            "application/rss+xml; charset=utf-8",
            "public, max-age=3600",
        ),
        (
            "/atom.xml",
            FeedFormat::Atom,
            "application/atom+xml; charset=utf-8",
            "public, max-age=3600",
        ),
        (
            "/feed.json",
            FeedFormat::Json,
            "application/feed+json; charset=utf-8",
            "public, max-age=3600",
        ),
        (
            "/uncached.json",
            FeedFormat::Json,
            "application/feed+json; charset=utf-8",
            "private, no-store",
        ),
    ] {
        let response = get(&router, path).await?;
        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert_eq!(headers["content-type"], content_type);
        assert_eq!(headers.get_all("content-type").iter().count(), 1);
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(headers["cache-control"], cache_control);

        let body = response.into_body().collect().await?.to_bytes();
        let body = std::str::from_utf8(&body)?;
        assert_eq!(body, model.render(format)?);
        if path.ends_with(".json") {
            let document: Value = serde_json::from_str(body)?;
            assert_eq!(document["version"], "https://jsonfeed.org/version/1.1");
            assert_eq!(document["items"][0]["content_text"], "First update");
        } else {
            let document = Document::parse(body)?;
            if format == FeedFormat::Atom {
                assert!(document.root_element().has_tag_name((ATOM, "feed")));
                assert!(
                    document
                        .descendants()
                        .any(|node| node.has_tag_name((ATOM, "entry")))
                );
            } else {
                assert_eq!(document.root_element().attribute("version"), Some("2.0"));
                assert!(document.descendants().any(|node| node.has_tag_name("item")));
            }
        }
    }
    assert_eq!(get(&router, "/missing").await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[test]
fn response_builder_rejects_bad_headers_and_propagates_render_errors() -> Result<(), FeedError> {
    let mut model = feed()?;
    for header in [
        "",
        " \t ",
        "no-store\r\nx-injected: yes",
        "no-store\n",
        "no-store\u{0}",
    ] {
        assert!(matches!(
            model.to_response_with_cache_control(FeedFormat::Rss, header),
            Err(FeedError::InvalidCacheControl)
        ));
    }
    model.description.clear();
    assert!(matches!(
        model.to_rss_response(),
        Err(FeedError::MissingField("feed.description"))
    ));
    Ok(())
}

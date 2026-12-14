# Syndication feeds (RSS 2.0, Atom 1.0, JSON Feed 1.1)

This original package builds and renders RSS 2.0, Atom 1.0 (RFC 4287), and JSON Feed 1.1 documents from a single typed model and returns HTTP responses in Laravel for Rust 0.3.

## Model and rendering contract

- `Feed`, `FeedItem`, `FeedAuthor`, `FeedEnclosure`, and `FeedTimestamp` represent feed metadata, entries, authors, attachments, and validated UTC timestamps (`1970–9999`, second precision).
- `FeedFormat` (`Rss`, `Atom`, `Json`) defines the wire format and `Content-Type` (`application/rss+xml; charset=utf-8`, `application/atom+xml; charset=utf-8`, `application/feed+json; charset=utf-8`).
- `Feed::render`, `render_rss`, `render_atom`, and `render_json` validate required fields, `http(s)` URLs, RFC 9110 MIME types, BCP 47 language tags, basic ASCII email addresses, Atom absolute IRI identifiers, XML-safe RSS GUIDs, JSON Feed unique item IDs, and XML escaping with illegal control-character stripping before emitting output.
- RSS 2.0 uses RFC 2822 timestamps (`pubDate`, `lastBuildDate`), HTML-escapes plain-text summaries/fallbacks inside `<description>` before XML serialization, emits `<atom:link rel="self">` when `self_url` is set, emits `<author>` when email is present or `<dc:creator>` otherwise, emits `<content:encoded>` for HTML content, and emits the first enclosure for validator compatibility.
- Atom 1.0 uses RFC 3339 timestamps, resolves feed `<id>` from explicit `id`, `self_url`, or `link`, requires an update/publication timestamp on every entry and feed, requires a feed author or entry-level authors on every entry, permits repeated entry IDs for revisions per RFC 4287 §4.1.1, and prefers HTML when both HTML and text content are present.
- JSON Feed 1.1 emits `https://jsonfeed.org/version/1.1`, RFC 3339 dates, all attachments, rejects duplicate item IDs, and falls back to `summary` or `""` for `content_text` when both content fields are omitted.

## Laravel integration

Enabled by default behind the `laravel` Cargo feature (disable default features for framework-free use):

- `Feed::to_response`, `to_response_with_cache_control`, `to_rss_response`, `to_atom_response`, and `to_json_response` return `Result<laravel::http::Response, FeedError>` with `200 OK`, the format's `Content-Type`, `X-Content-Type-Options: nosniff`, and `Cache-Control: public, max-age=3600` by default.

## Scope

The package generates syndication documents and HTTP responses in memory. Querying items from a database, ETag or CDN caching, and feed discovery `<link>` tags in HTML templates belong in the application layer.

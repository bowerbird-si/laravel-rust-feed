# Getting started

Install the crate, build one `Feed` with validated `FeedTimestamp` values, and serve RSS 2.0, Atom 1.0, and JSON Feed 1.1 routes in Laravel for Rust.

## Install

Use Rust 1.99 or later with Laravel for Rust 0.3.

```shellscript
cargo add laravel-rust-feed --git https://github.com/bowerbird-si/laravel-rust-feed
```

The default `laravel` feature adds HTTP response helpers. Disable default features with `--no-default-features` to render RSS, Atom, and JSON Feed strings without the framework.

## Render RSS 2.0, Atom 1.0, and JSON Feed 1.1

The [quick-start example](../crates/laravel-rust-feed/examples/quickstart.rs) creates one `Feed`, adds a `FeedItem` with a UTC `FeedTimestamp`, and renders all three formats with `feed.render(format)`.

| Format | `FeedFormat` | `Content-Type` | Date format |
| --- | --- | --- | --- |
| RSS 2.0 | `FeedFormat::Rss` | `application/rss+xml; charset=utf-8` | RFC 2822 |
| Atom 1.0 | `FeedFormat::Atom` | `application/atom+xml; charset=utf-8` | RFC 3339 |
| JSON Feed 1.1 | `FeedFormat::Json` | `application/feed+json; charset=utf-8` | RFC 3339 |

## Serve feeds in Laravel

See the [Laravel route example](../crates/laravel-rust-feed/examples/laravel.rs) for mounting `/feed.xml`, `/atom.xml`, and `/feed.json` from one shared feed. Call `feed.to_response(format)` (or `to_rss_response`, `to_atom_response`, `to_json_response`) to return `200 OK` with the matching `Content-Type`, `X-Content-Type-Options: nosniff`, and `Cache-Control: public, max-age=3600`.

Read the [cookbook](cookbook.md) for enclosures, HTML bodies, and custom cache control.

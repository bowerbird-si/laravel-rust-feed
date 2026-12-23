# laravel-rust-feed

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-feed/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-feed/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-feed?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-feed) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-feed?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-feed) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-feed/blob/main/crates/laravel-rust-feed/src/lib.rs) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

RSS 2.0, Atom 1.0, and JSON Feed 1.1 builder and HTTP responses for Laravel for Rust. Build one typed feed and render validated XML or JSON responses for every syndication format.

## Quick start

```shellscript
cargo add laravel-rust-feed
```

```rust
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
```

See the [compiled example](https://github.com/bowerbird-si/laravel-rust-feed/blob/main/crates/laravel-rust-feed/examples/quickstart.rs).

## Installation and configuration

The default `laravel` feature provides `Feed::to_response`, `to_response_with_cache_control`, `to_rss_response`, `to_atom_response`, and `to_json_response`. Install with `--no-default-features` to build and render feeds without Laravel.

Read [Getting started](https://github.com/bowerbird-si/laravel-rust-feed/blob/main/docs/getting-started.md) for Laravel routes, enclosures, timestamps, and format-specific validation rules.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-feed` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
16 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-feed`](https://github.com/bowerbird-si/laravel-go-feed): the Go version of this package.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](https://github.com/bowerbird-si/laravel-rust-feed/blob/main/CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Implements [RSS 2.0](https://www.rssboard.org/rss-specification), [Atom 1.0 (RFC 4287)](https://www.rfc-editor.org/rfc/rfc4287.html), and [JSON Feed 1.1](https://www.jsonfeed.org/version/1.1/) for Laravel for Rust.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.

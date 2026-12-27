# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-feed = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-feed = "0.4"
```

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The requirement line in the getting-started guide names the current framework version.

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-feed = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-feed = "0.3"
```

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-feed = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-feed = "0.2"
```


## [0.1.0] - 2026-12-14

### Added

- Unified syndication feed model (`Feed`, `FeedItem`, `FeedAuthor`, `FeedEnclosure`, `FeedTimestamp`, `FeedFormat`, `FeedError`) rendering validated RSS 2.0, Atom 1.0 (RFC 4287), and JSON Feed 1.1 documents.
- Strict validation for `http(s)` URLs, absolute Atom IRIs, RFC 9110 enclosure MIME types, BCP 47 language tags, XML-safe RSS GUIDs, required Atom timestamps and authors, unique JSON Feed item IDs, UTC dates (`1970–9999`), RFC 2822 / RFC 3339 formatting, and XML/HTML escaping.
- Laravel for Rust 0.3 HTTP response helpers (`to_response`, `to_response_with_cache_control`, `to_rss_response`, `to_atom_response`, `to_json_response`) behind the default `laravel` feature, plus framework-free mode, conformance tests, compiled examples, and docs.

# 0001. Unified feed model with per-format strict validation

## Decision

- Represent syndication data once with `Feed`, `FeedItem`, `FeedAuthor`, `FeedEnclosure`, and a zero-dependency UTC `FeedTimestamp`, and validate format-specific protocol constraints when rendering each target format (`Rss`, `Atom`, `Json`).
- Enforce RFC 4287 requirements for Atom (absolute IRI IDs, required `<updated>`, required authors) and JSON Feed 1.1 uniqueness rules via typed `FeedError` variants rather than emitting invalid XML or silently dropping required fields.

## Consequences

- Applications serve RSS 2.0, Atom 1.0, and JSON Feed 1.1 from the same builder without duplicating item mapping logic.
- Invalid URLs, out-of-range dates, missing Atom timestamps, or duplicate item IDs fail fast with actionable `FeedError` values instead of reaching feed aggregators as broken documents.

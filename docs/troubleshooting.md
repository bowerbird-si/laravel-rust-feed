# Troubleshooting

Diagnose protocol validation errors when rendering RSS 2.0, Atom 1.0, and JSON Feed 1.1 documents.

| Error | Cause | Fix |
| --- | --- | --- |
| `FeedError::MissingTimestamp` | Atom 1.0 requires `<updated>` on `<feed>` and every `<entry>`. An empty feed had no `updated`, or an entry lacked both `updated` and `published`. | Set `with_updated` on the feed (for empty feeds) and `with_published` or `with_updated` on every item. |
| `FeedError::MissingAuthor` | Atom 1.0 requires a feed-level author unless every entry defines its own author. | Add at least one `FeedAuthor` on the feed with `with_author`, or add an author on every `FeedItem`. |
| `FeedError::InvalidAtomId` | Atom 1.0 `<id>` values must be absolute IRIs (such as `https://example.com/post/1` or `tag:example.com,2026:1`). | Pass a full `https://` URL or `tag:` / `urn:` URI as the item `id` or feed `with_id`. |
| `FeedError::DuplicateItemId` | Two items in the same feed shared an identical `id`. | Assign each `FeedItem` a unique persistent identifier. |
| `FeedError::InvalidUrl` | A feed link, self URL, icon, author URL, item link, or enclosure URL was not a valid `http://` or `https://` URL. | Use absolute `http://` or `https://` URLs with no whitespace or control characters. |
| `FeedError::InvalidTimestamp` | `FeedTimestamp::from_unix_secs` or `from_ymd_hms` received an out-of-range year (outside `1970–9999`) or invalid calendar date/time. | Supply a valid UTC date/time between 1970 and 9999. |
| `FeedError::InvalidEmail` | `FeedAuthor::with_email` received a blank or malformed email address. | Supply a syntactically valid email address or omit `with_email` to use `<dc:creator>` in RSS. |
| `FeedError::InvalidCacheControl` | `to_response_with_cache_control` received a blank value or invalid HTTP header characters. | Provide a non-blank ASCII `Cache-Control` directive such as `public, max-age=300`. |

# Troubleshooting

Diagnose protocol validation errors when rendering RSS 2.0, Atom 1.0, and JSON Feed 1.1 documents.

| Error | Cause | Fix |
| --- | --- | --- |
| `FeedError::MissingTimestamp` | Atom 1.0 requires `<updated>` on `<feed>` and every `<entry>`. An empty feed had no `updated`, or an entry lacked both `updated` and `published`. | Set `with_updated` on the feed (for empty feeds) and `with_published` or `with_updated` on every item. |
| `FeedError::MissingAuthor` | Atom 1.0 requires a feed-level author unless every entry defines its own author. | Add at least one `FeedAuthor` on the feed with `with_author`, or add an author on every `FeedItem`. |
| `FeedError::InvalidAtomId` | Atom 1.0 `<id>` values must be absolute IRIs (such as `https://example.com/post/1` or `tag:example.com,2026:1`). | Pass a full `https://` URL or `tag:` / `urn:` URI as the item `id` or feed `with_id`. |
| `FeedError::DuplicateItemId` | Two items in a JSON Feed shared an identical `id` (Atom 1.0 permits repeated entry IDs for revisions per RFC 4287). | Assign each `FeedItem` a unique persistent identifier when rendering JSON Feed. |
| `FeedError::InvalidItemId` | An item `id` contained control or non-XML characters that would be stripped when serializing RSS `<guid>`. | Use valid XML 1.0 characters for every item identifier. |
| `FeedError::InvalidMimeType` | An enclosure `mime_type` was not a valid `type/subtype` media type (such as `audio/mpeg`). | Pass a full RFC 9110 media type with both type and subtype. |
| `FeedError::InvalidLanguage` | `Feed::with_language` received a value that is not a valid BCP 47 language tag (such as `en_US`). | Use hyphen-separated BCP 47 tags such as `en` or `en-US`. |
| `FeedError::InvalidUrl` | A feed link, self URL, icon, author URL, item link, or enclosure URL was not a valid `http://` or `https://` URL. | Use absolute `http://` or `https://` URLs with valid authority, path, query, and at most one `#` fragment. |
| `FeedError::InvalidTimestamp` | `FeedTimestamp::from_unix_secs` or `from_ymd_hms` received an out-of-range year (outside `1970–9999`) or invalid calendar date/time. | Supply a valid UTC date/time between 1970 and 9999. |
| `FeedError::InvalidEmail` | `FeedAuthor::with_email` failed the basic ASCII dot-atom and domain subset check (quoted local parts and domain literals are not accepted). | Supply a plain ASCII `local@domain` address or omit `with_email` to use `<dc:creator>` in RSS. |
| `FeedError::InvalidCacheControl` | `to_response_with_cache_control` received a blank value or invalid HTTP header characters. | Provide a non-blank ASCII `Cache-Control` directive such as `public, max-age=300`. |

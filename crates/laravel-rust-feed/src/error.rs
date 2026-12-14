use thiserror::Error;

/// An input or serialization error while building a feed or response.
///
/// ```
/// use laravel_rust_feed::{FeedError, FeedTimestamp};
///
/// assert!(matches!(FeedTimestamp::from_unix_secs(-1), Err(FeedError::InvalidTimestamp)));
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FeedError {
    /// A required field is empty or consists entirely of whitespace.
    ///
    /// ```
    /// use laravel_rust_feed::FeedError;
    ///
    /// assert!(FeedError::MissingField("feed.title").to_string().contains("feed.title"));
    /// ```
    #[error("missing required field: {0}")]
    MissingField(&'static str),
    /// A URL field must contain an absolute HTTP or HTTPS URL with a host.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError};
    ///
    /// assert!(matches!(Feed::new("News", "/news", "Site news").render_rss(),
    ///     Err(FeedError::InvalidUrl("feed.link"))));
    /// ```
    #[error("invalid HTTP or HTTPS URL in {0}")]
    InvalidUrl(&'static str),
    /// An author's email fails the basic address checks.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedAuthor, FeedError};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news")
    ///     .with_author(FeedAuthor::new("Editorial team").with_email("invalid"));
    /// assert!(matches!(feed.render_json(), Err(FeedError::InvalidEmail)));
    /// ```
    #[error("invalid author email")]
    InvalidEmail,
    /// A UTC timestamp falls outside 1970–9999 or contains an invalid calendar or time component.
    ///
    /// ```
    /// use laravel_rust_feed::{FeedError, FeedTimestamp};
    ///
    /// assert!(matches!(FeedTimestamp::from_ymd_hms(2100, 2, 29, 0, 0, 0),
    ///     Err(FeedError::InvalidTimestamp)));
    /// ```
    #[error("invalid UTC timestamp (supported years: 1970–9999)")]
    InvalidTimestamp,
    /// An Atom feed or entry lacks a timestamp for its required update date.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError};
    ///
    /// assert!(matches!(Feed::new("News", "https://example.com", "").render_atom(),
    ///     Err(FeedError::MissingTimestamp)));
    /// ```
    #[error("Atom requires an update timestamp for the feed and every entry")]
    MissingTimestamp,
    /// Atom requires a feed author or an author on each entry.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError, FeedTimestamp};
    ///
    /// let feed = Feed::new("News", "https://example.com", "")
    ///     .with_updated(FeedTimestamp::from_unix_secs(0)?);
    /// assert!(matches!(feed.render_atom(), Err(FeedError::MissingAuthor)));
    /// # Ok::<(), FeedError>(())
    /// ```
    #[error("Atom requires a feed author or at least one author on every entry")]
    MissingAuthor,
    /// An Atom identifier must be an absolute IRI, such as a URL, URN, or tag identifier.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError};
    ///
    /// let feed = Feed::new("News", "https://example.com", "").with_id("news");
    /// assert!(matches!(feed.render_atom(), Err(FeedError::InvalidAtomId("feed.id"))));
    /// ```
    #[error("invalid absolute Atom identifier in {0}")]
    InvalidAtomId(&'static str),
    /// Two items share an identifier in a JSON Feed.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError, FeedItem};
    ///
    /// let item = FeedItem::new("first", "First post", "https://example.com/first");
    /// let feed = Feed::new("News", "https://example.com", "").add_item(item.clone()).add_item(item);
    /// assert!(matches!(feed.render_json(), Err(FeedError::DuplicateItemId)));
    /// ```
    #[error("JSON Feed item identifiers must be unique")]
    DuplicateItemId,
    /// An item identifier contains characters that cannot be represented verbatim in RSS XML.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError, FeedItem};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news")
    ///     .add_item(FeedItem::new("a\0b", "Post", "https://example.com/post"));
    /// assert!(matches!(feed.render_rss(), Err(FeedError::InvalidItemId)));
    /// ```
    #[error("item identifier contains characters invalid in XML")]
    InvalidItemId,
    /// An enclosure MIME type is not a valid `type/subtype` media type.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedEnclosure, FeedError, FeedItem};
    ///
    /// let item = FeedItem::new("first", "Post", "https://example.com/post")
    ///     .with_enclosure(FeedEnclosure::new("https://example.com/a.mp3", 10, "audio"));
    /// let feed = Feed::new("News", "https://example.com", "Site news").add_item(item);
    /// assert!(matches!(feed.render_rss(), Err(FeedError::InvalidMimeType)));
    /// ```
    #[error("invalid enclosure MIME type")]
    InvalidMimeType,
    /// A feed language tag is not a valid BCP 47 tag.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news").with_language("en_US");
    /// assert!(matches!(feed.render_json(), Err(FeedError::InvalidLanguage)));
    /// ```
    #[error("invalid BCP 47 language tag")]
    InvalidLanguage,
    /// The supplied cache policy is blank or cannot be used as an HTTP header value.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedError, FeedFormat};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news");
    /// assert!(matches!(feed.to_response_with_cache_control(FeedFormat::Rss, ""),
    ///     Err(FeedError::InvalidCacheControl)));
    /// ```
    #[cfg(feature = "laravel")]
    #[error("invalid Cache-Control header value")]
    InvalidCacheControl,
    /// The JSON serializer could not write the feed.
    ///
    /// ```
    /// use laravel_rust_feed::FeedError;
    ///
    /// let error = serde_json::from_str::<String>("true").unwrap_err();
    /// assert!(matches!(FeedError::from(error), FeedError::Json(_)));
    /// ```
    #[error("could not serialize JSON Feed: {0}")]
    Json(#[from] serde_json::Error),
}

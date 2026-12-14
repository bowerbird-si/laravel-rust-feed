//! Build RSS 2.0, Atom 1.0, and JSON Feed 1.1 documents.
//!
//! ```
//! use laravel_rust_feed::{Feed, FeedItem};
//!
//! let rss = Feed::new("News", "https://example.com", "Site news")
//!     .add_item(FeedItem::new("first", "First post", "https://example.com/first"))
//!     .render_rss()?;
//! assert!(rss.contains("<title>First post</title>"));
//! # Ok::<(), laravel_rust_feed::FeedError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod json;
#[cfg(feature = "laravel")]
mod laravel;
mod model;
mod timestamp;
mod validation;
mod xml;

pub use error::FeedError;
pub use model::{Feed, FeedAuthor, FeedEnclosure, FeedItem};
pub use timestamp::FeedTimestamp;

/// A syndication format supported by [Feed::render].
///
/// ```
/// use laravel_rust_feed::FeedFormat;
///
/// assert_eq!(FeedFormat::Json.content_type(), "application/feed+json; charset=utf-8");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FeedFormat {
    /// RSS 2.0.
    ///
    /// ```
    /// assert!(laravel_rust_feed::FeedFormat::Rss.content_type().starts_with("application/rss+xml"));
    /// ```
    Rss,
    /// Atom 1.0.
    ///
    /// ```
    /// assert!(laravel_rust_feed::FeedFormat::Atom.content_type().starts_with("application/atom+xml"));
    /// ```
    Atom,
    /// JSON Feed 1.1.
    ///
    /// ```
    /// assert!(laravel_rust_feed::FeedFormat::Json.content_type().starts_with("application/feed+json"));
    /// ```
    Json,
}

impl FeedFormat {
    /// The media type and UTF-8 charset of a rendered document.
    ///
    /// ```
    /// use laravel_rust_feed::FeedFormat;
    ///
    /// assert_eq!(FeedFormat::Rss.content_type(), "application/rss+xml; charset=utf-8");
    /// ```
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Rss => "application/rss+xml; charset=utf-8",
            Self::Atom => "application/atom+xml; charset=utf-8",
            Self::Json => "application/feed+json; charset=utf-8",
        }
    }
}

/// The version of this crate.
///
/// ```
/// assert_eq!(laravel_rust_feed::version(), env!("CARGO_PKG_VERSION"));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

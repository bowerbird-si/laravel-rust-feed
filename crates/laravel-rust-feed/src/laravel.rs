use ::laravel::axum::body::Body;
use ::laravel::axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, HeaderValue, X_CONTENT_TYPE_OPTIONS};
use ::laravel::http::Response;

use crate::{Feed, FeedError, FeedFormat};

impl Feed {
    /// Render a Laravel response with a one-hour public cache lifetime.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedFormat};
    ///
    /// let response = Feed::new("News", "https://example.com", "Site news")
    ///     .to_response(FeedFormat::Rss)?;
    /// assert_eq!(response.headers()["cache-control"], "public, max-age=3600");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_response(&self, format: FeedFormat) -> Result<Response, FeedError> {
        self.to_response_with_cache_control(format, "public, max-age=3600")
    }

    /// Render a 200 OK Laravel response with a custom Cache-Control header.
    ///
    /// The value must be non-blank and suitable for an HTTP header. The caller
    /// supplies the cache directives. The content type and nosniff header
    /// are set by this method.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedFormat};
    ///
    /// let response = Feed::new("News", "https://example.com", "Site news")
    ///     .to_response_with_cache_control(FeedFormat::Json, "no-store")?;
    /// assert_eq!(response.headers()["cache-control"], "no-store");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_response_with_cache_control(
        &self,
        format: FeedFormat,
        cache_control: &str,
    ) -> Result<Response, FeedError> {
        if cache_control.trim().is_empty() {
            return Err(FeedError::InvalidCacheControl);
        }
        let cache_control =
            HeaderValue::from_str(cache_control).map_err(|_| FeedError::InvalidCacheControl)?;
        let mut response = Response::new(Body::from(self.render(format)?));
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(format.content_type()));
        headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
        headers.insert(CACHE_CONTROL, cache_control);
        Ok(response)
    }

    /// Render an RSS 2.0 response with the default cache policy.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let response = Feed::new("News", "https://example.com", "Site news").to_rss_response()?;
    /// assert_eq!(response.headers()["content-type"], "application/rss+xml; charset=utf-8");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_rss_response(&self) -> Result<Response, FeedError> {
        self.to_response(FeedFormat::Rss)
    }

    /// Render an Atom 1.0 response with the default cache policy.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedAuthor, FeedTimestamp};
    ///
    /// let response = Feed::new("News", "https://example.com", "")
    ///     .with_author(FeedAuthor::new("Editorial team"))
    ///     .with_updated(FeedTimestamp::from_unix_secs(0)?)
    ///     .to_atom_response()?;
    /// assert_eq!(response.headers()["content-type"], "application/atom+xml; charset=utf-8");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_atom_response(&self) -> Result<Response, FeedError> {
        self.to_response(FeedFormat::Atom)
    }

    /// Render a JSON Feed 1.1 response with the default cache policy.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let response = Feed::new("News", "https://example.com", "").to_json_response()?;
    /// assert_eq!(response.headers()["content-type"], "application/feed+json; charset=utf-8");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_json_response(&self) -> Result<Response, FeedError> {
        self.to_response(FeedFormat::Json)
    }
}

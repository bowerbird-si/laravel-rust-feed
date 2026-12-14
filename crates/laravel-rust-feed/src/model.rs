use crate::{FeedError, FeedFormat, FeedTimestamp, json, validation, xml};

/// A person or organization credited for a feed or entry.
///
/// ```
/// use laravel_rust_feed::FeedAuthor;
///
/// let author = FeedAuthor::new("Editorial team");
/// assert_eq!(author.name, "Editorial team");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FeedAuthor {
    /// Display name.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// assert_eq!(FeedAuthor::new("Editorial team").name, "Editorial team");
    /// ```
    pub name: String,
    /// Optional email address. JSON Feed omits email addresses.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// assert_eq!(FeedAuthor::new("Editorial team").email, None);
    /// ```
    pub email: Option<String>,
    /// Optional HTTP or HTTPS author profile URL.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// assert_eq!(FeedAuthor::new("Editorial team").url, None);
    /// ```
    pub url: Option<String>,
}

impl FeedAuthor {
    /// Create an author with a display name.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// let author = FeedAuthor::new("Editorial team");
    /// assert_eq!(author.name, "Editorial team");
    /// ```
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: None,
            url: None,
        }
    }

    /// Set the email address.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// let value = FeedAuthor::new("Editorial team")
    ///     .with_email(["editor", "example.com"].join("@"));
    /// assert!(value.email.is_some());
    /// ```
    pub fn with_email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Set the profile URL.
    ///
    /// ```
    /// use laravel_rust_feed::FeedAuthor;
    ///
    /// let value = FeedAuthor::new("Editorial team")
    ///     .with_url("https://example.com/about");
    /// assert!(value.url.is_some());
    /// ```
    pub fn with_url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
}

/// A media attachment and its metadata.
///
/// ```
/// use laravel_rust_feed::FeedEnclosure;
///
/// assert_eq!(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg").length, 24);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FeedEnclosure {
    /// HTTP or HTTPS URL of the attachment.
    ///
    /// ```
    /// use laravel_rust_feed::FeedEnclosure;
    ///
    /// assert_eq!(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg").url, "https://example.com/audio");
    /// ```
    pub url: String,
    /// Size of the attachment in bytes.
    ///
    /// ```
    /// use laravel_rust_feed::FeedEnclosure;
    ///
    /// assert_eq!(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg").length, 24);
    /// ```
    pub length: u64,
    /// MIME media type of the attachment.
    ///
    /// ```
    /// use laravel_rust_feed::FeedEnclosure;
    ///
    /// assert_eq!(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg").mime_type, "audio/mpeg");
    /// ```
    pub mime_type: String,
}

impl FeedEnclosure {
    /// Create an attachment with its URL, byte length, and media type.
    ///
    /// ```
    /// use laravel_rust_feed::FeedEnclosure;
    ///
    /// assert_eq!(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg").length, 24);
    /// ```
    pub fn new(url: impl Into<String>, length: u64, mime_type: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            length,
            mime_type: mime_type.into(),
        }
    }
}

/// An entry shared across the three syndication formats.
///
/// ```
/// use laravel_rust_feed::FeedItem;
///
/// let item = FeedItem::new("first", "First post", "https://example.com/first");
/// assert_eq!(item.title, "First post");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FeedItem {
    /// Stable item identifier. Atom requires an absolute IRI.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").id, "first");
    /// ```
    pub id: String,
    /// Display title of the entry.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").title, "First post");
    /// ```
    pub title: String,
    /// HTTP or HTTPS URL of the entry.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").link, "https://example.com/first");
    /// ```
    pub link: String,
    /// Short plain text description of the entry.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").summary, None);
    /// ```
    pub summary: Option<String>,
    /// HTML markup supplied by the publisher. Atom prefers it over plain text.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").content_html, None);
    /// ```
    pub content_html: Option<String>,
    /// Plain text entry body.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").content_text, None);
    /// ```
    pub content_text: Option<String>,
    /// Original publication time.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").published, None);
    /// ```
    pub published: Option<FeedTimestamp>,
    /// Most recent modification time.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").updated, None);
    /// ```
    pub updated: Option<FeedTimestamp>,
    /// Entry authors in insertion order.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert!(FeedItem::new("first", "First post", "https://example.com/first").authors.is_empty());
    /// ```
    pub authors: Vec<FeedAuthor>,
    /// Categories or tags in insertion order.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert!(FeedItem::new("first", "First post", "https://example.com/first").categories.is_empty());
    /// ```
    pub categories: Vec<String>,
    /// Attached media in insertion order. RSS emits the first enclosure.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert!(FeedItem::new("first", "First post", "https://example.com/first").enclosures.is_empty());
    /// ```
    pub enclosures: Vec<FeedEnclosure>,
    /// Mark the RSS GUID as a permanent HTTP or HTTPS URL.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// assert_eq!(FeedItem::new("first", "First post", "https://example.com/first").guid_is_permalink, false);
    /// ```
    pub guid_is_permalink: bool,
}

impl FeedItem {
    /// Create an entry with no optional metadata, authors, categories, or enclosures.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let item = FeedItem::new("first", "First post", "https://example.com/first");
    /// assert_eq!(item.title, "First post");
    /// ```
    pub fn new(id: impl Into<String>, title: impl Into<String>, link: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            link: link.into(),
            summary: None,
            content_html: None,
            content_text: None,
            published: None,
            updated: None,
            authors: Vec::new(),
            categories: Vec::new(),
            enclosures: Vec::new(),
            guid_is_permalink: false,
        }
    }

    /// Set the summary.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_summary("A short update");
    /// assert!(value.summary.is_some());
    /// ```
    pub fn with_summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    /// Set the HTML body.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_content_html("<p>News</p>");
    /// assert!(value.content_html.is_some());
    /// ```
    pub fn with_content_html(mut self, value: impl Into<String>) -> Self {
        self.content_html = Some(value.into());
        self
    }

    /// Set the plain text body.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_content_text("News");
    /// assert!(value.content_text.is_some());
    /// ```
    pub fn with_content_text(mut self, value: impl Into<String>) -> Self {
        self.content_text = Some(value.into());
        self
    }

    /// Set the publication time.
    ///
    /// ```
    /// use laravel_rust_feed::{FeedItem, FeedTimestamp};
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_published(FeedTimestamp::from_unix_secs(0)?);
    /// assert!(value.published.is_some());
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn with_published(mut self, value: FeedTimestamp) -> Self {
        self.published = Some(value);
        self
    }

    /// Set the last update time.
    ///
    /// ```
    /// use laravel_rust_feed::{FeedItem, FeedTimestamp};
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_updated(FeedTimestamp::from_unix_secs(0)?);
    /// assert!(value.updated.is_some());
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn with_updated(mut self, value: FeedTimestamp) -> Self {
        self.updated = Some(value);
        self
    }

    /// Append an author.
    ///
    /// ```
    /// use laravel_rust_feed::{FeedItem, FeedAuthor};
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_author(FeedAuthor::new("Editorial team"));
    /// assert_eq!(value.authors.len(), 1);
    /// ```
    pub fn with_author(mut self, value: FeedAuthor) -> Self {
        self.authors.push(value);
        self
    }

    /// Append a category.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_category("News");
    /// assert_eq!(value.categories.len(), 1);
    /// ```
    pub fn with_category(mut self, value: impl Into<String>) -> Self {
        self.categories.push(value.into());
        self
    }

    /// Append an enclosure.
    ///
    /// ```
    /// use laravel_rust_feed::{FeedItem, FeedEnclosure};
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_enclosure(FeedEnclosure::new("https://example.com/audio", 24, "audio/mpeg"));
    /// assert_eq!(value.enclosures.len(), 1);
    /// ```
    pub fn with_enclosure(mut self, value: FeedEnclosure) -> Self {
        self.enclosures.push(value);
        self
    }

    /// Set whether RSS treats the item ID as a permalink.
    ///
    /// ```
    /// use laravel_rust_feed::FeedItem;
    ///
    /// let value = FeedItem::new("first", "First post", "https://example.com/first")
    ///     .with_guid_is_permalink(true);
    /// assert!(value.guid_is_permalink);
    /// ```
    pub fn with_guid_is_permalink(mut self, value: bool) -> Self {
        self.guid_is_permalink = value;
        self
    }
}

/// A feed and its entries in insertion order.
///
/// ```
/// use laravel_rust_feed::Feed;
///
/// let feed = Feed::new("News", "https://example.com", "Site news");
/// assert_eq!(feed.language.as_deref(), Some("en"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Feed {
    /// Display title of the feed.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").title, "News");
    /// ```
    pub title: String,
    /// HTTP or HTTPS URL of the associated website.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").link, "https://example.com");
    /// ```
    pub link: String,
    /// Feed description. RSS requires a non-blank value.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").description, "Site news");
    /// ```
    pub description: String,
    /// Explicit absolute Atom identifier. The default is the self URL or website URL.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").id, None);
    /// ```
    pub id: Option<String>,
    /// HTTP or HTTPS URL of this feed document.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").self_url, None);
    /// ```
    pub self_url: Option<String>,
    /// Feed language tag. Defaults to English. Set it to None to omit it.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").language.as_deref(), Some("en"));
    /// ```
    pub language: Option<String>,
    /// Explicit last update time. The fallback is the latest timestamp on any item.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").updated, None);
    /// ```
    pub updated: Option<FeedTimestamp>,
    /// HTTP or HTTPS URL of the feed icon.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").icon, None);
    /// ```
    pub icon: Option<String>,
    /// Copyright notice for RSS and Atom.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert_eq!(Feed::new("News", "https://example.com", "Site news").copyright, None);
    /// ```
    pub copyright: Option<String>,
    /// Feed authors in insertion order.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert!(Feed::new("News", "https://example.com", "Site news").authors.is_empty());
    /// ```
    pub authors: Vec<FeedAuthor>,
    /// Entries in publication order as supplied by the caller.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// assert!(Feed::new("News", "https://example.com", "Site news").items.is_empty());
    /// ```
    pub items: Vec<FeedItem>,
}

impl Feed {
    /// Create a feed with language set to English and an empty item list.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news");
    /// assert_eq!(feed.language.as_deref(), Some("en"));
    /// ```
    pub fn new(title: impl Into<String>, link: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            link: link.into(),
            description: description.into(),
            id: None,
            self_url: None,
            language: Some("en".into()),
            updated: None,
            icon: None,
            copyright: None,
            authors: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Set the Atom identifier.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_id("tag:example.com,2026:news");
    /// assert!(value.id.is_some());
    /// ```
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Set the URL of this feed document.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_self_url("https://example.com/feed.xml");
    /// assert!(value.self_url.is_some());
    /// ```
    pub fn with_self_url(mut self, value: impl Into<String>) -> Self {
        self.self_url = Some(value.into());
        self
    }

    /// Set the language tag.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_language("nl");
    /// assert!(value.language.is_some());
    /// ```
    pub fn with_language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    /// Set the last update time.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedTimestamp};
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_updated(FeedTimestamp::from_unix_secs(0)?);
    /// assert!(value.updated.is_some());
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn with_updated(mut self, value: FeedTimestamp) -> Self {
        self.updated = Some(value);
        self
    }

    /// Set the feed icon URL.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_icon("https://example.com/icon.png");
    /// assert!(value.icon.is_some());
    /// ```
    pub fn with_icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    /// Set the copyright notice.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_copyright("Example publication");
    /// assert!(value.copyright.is_some());
    /// ```
    pub fn with_copyright(mut self, value: impl Into<String>) -> Self {
        self.copyright = Some(value.into());
        self
    }

    /// Append an author.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedAuthor};
    ///
    /// let value = Feed::new("News", "https://example.com", "Site news")
    ///     .with_author(FeedAuthor::new("Editorial team"));
    /// assert_eq!(value.authors.len(), 1);
    /// ```
    pub fn with_author(mut self, value: FeedAuthor) -> Self {
        self.authors.push(value);
        self
    }

    /// Append an entry and return the feed for chaining.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedItem};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news")
    ///     .add_item(FeedItem::new("first", "First post", "https://example.com/first"));
    /// assert_eq!(feed.items.len(), 1);
    /// ```
    pub fn add_item(mut self, item: FeedItem) -> Self {
        self.push_item(item);
        self
    }

    /// Append an entry to an existing feed.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedItem};
    ///
    /// let mut feed = Feed::new("News", "https://example.com", "Site news");
    /// feed.push_item(FeedItem::new("first", "First post", "https://example.com/first"));
    /// assert_eq!(feed.items[0].id, "first");
    /// ```
    pub fn push_item(&mut self, item: FeedItem) -> &mut Self {
        self.items.push(item);
        self
    }

    /// Validate and render the feed in the selected format.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedFormat};
    ///
    /// let feed = Feed::new("News", "https://example.com", "Site news");
    /// assert_eq!(feed.render(FeedFormat::Rss)?, feed.render_rss()?);
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn render(&self, format: FeedFormat) -> Result<String, FeedError> {
        match format {
            FeedFormat::Rss => self.render_rss(),
            FeedFormat::Atom => self.render_atom(),
            FeedFormat::Json => self.render_json(),
        }
    }

    /// Validate and render RSS 2.0. Items can omit publication dates.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let rss = Feed::new("News", "https://example.com", "Site news").render_rss()?;
    /// assert!(rss.contains("<rss version=\"2.0\">"));
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn render_rss(&self) -> Result<String, FeedError> {
        validation::feed(self)?;
        xml::rss(self)
    }

    /// Validate and render Atom 1.0.
    ///
    /// Each entry needs an update or publication time. Supply a feed author
    /// or at least one author on every entry. An empty feed needs a feed author
    /// and an explicit feed update time.
    ///
    /// ```
    /// use laravel_rust_feed::{Feed, FeedAuthor, FeedTimestamp};
    ///
    /// let atom = Feed::new("News", "https://example.com", "")
    ///     .with_author(FeedAuthor::new("Editorial team"))
    ///     .with_updated(FeedTimestamp::from_unix_secs(0)?)
    ///     .render_atom()?;
    /// assert!(atom.contains("<updated>1970-01-01T00:00:00Z</updated>"));
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn render_atom(&self) -> Result<String, FeedError> {
        validation::feed(self)?;
        xml::atom(self)
    }

    /// Validate and render JSON Feed 1.1.
    ///
    /// An entry without HTML or text content uses its summary as text content.
    /// If it also has no summary, its text content is an empty string.
    ///
    /// ```
    /// use laravel_rust_feed::Feed;
    ///
    /// let json = Feed::new("News", "https://example.com", "").render_json()?;
    /// assert!(json.contains("https://jsonfeed.org/version/1.1"));
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn render_json(&self) -> Result<String, FeedError> {
        validation::feed(self)?;
        json::render(self)
    }

    pub(crate) fn update_time(&self) -> Option<FeedTimestamp> {
        self.updated.or_else(|| {
            self.items
                .iter()
                .flat_map(|item| [item.updated, item.published])
                .flatten()
                .max()
        })
    }
}

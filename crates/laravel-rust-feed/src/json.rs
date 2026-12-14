use std::collections::HashSet;

use serde::Serialize;

use crate::{Feed, FeedAuthor, FeedEnclosure, FeedError, FeedItem};

#[derive(Serialize)]
struct Document<'a> {
    version: &'static str,
    title: &'a str,
    home_page_url: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    feed_url: Option<&'a str>,
    #[serde(skip_serializing_if = "str::is_empty")]
    description: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    authors: Vec<Author<'a>>,
    items: Vec<Item<'a>>,
}

#[derive(Serialize)]
struct Item<'a> {
    id: &'a str,
    url: &'a str,
    title: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    summary: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content_html: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content_text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_published: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_modified: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    authors: Vec<Author<'a>>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    tags: &'a [String],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment<'a>>,
}

#[derive(Serialize)]
struct Author<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<&'a str>,
}

#[derive(Serialize)]
struct Attachment<'a> {
    url: &'a str,
    mime_type: &'a str,
    size_in_bytes: u64,
}

pub(crate) fn render(feed: &Feed) -> Result<String, FeedError> {
    let mut ids = HashSet::with_capacity(feed.items.len());
    let mut items = Vec::with_capacity(feed.items.len());
    for item in &feed.items {
        if !ids.insert(item.id.as_str()) {
            return Err(FeedError::DuplicateItemId);
        }
        items.push(Item::from(item));
    }

    let document = Document {
        version: "https://jsonfeed.org/version/1.1",
        title: &feed.title,
        home_page_url: &feed.link,
        feed_url: feed.self_url.as_deref(),
        description: &feed.description,
        language: feed.language.as_deref(),
        icon: feed.icon.as_deref(),
        authors: feed.authors.iter().map(Author::from).collect(),
        items,
    };
    Ok(serde_json::to_string(&document)?)
}

impl<'a> From<&'a FeedItem> for Item<'a> {
    fn from(item: &'a FeedItem) -> Self {
        let content_html = item.content_html.as_deref();
        let content_text = item.content_text.as_deref().or_else(|| {
            content_html
                .is_none()
                .then(|| item.summary.as_deref().unwrap_or_default())
        });
        Self {
            id: &item.id,
            url: &item.link,
            title: &item.title,
            summary: item.summary.as_deref(),
            content_html,
            content_text,
            date_published: item.published.map(|date| date.to_rfc3339()),
            date_modified: item.updated.map(|date| date.to_rfc3339()),
            authors: item.authors.iter().map(Author::from).collect(),
            tags: &item.categories,
            attachments: item.enclosures.iter().map(Attachment::from).collect(),
        }
    }
}

impl<'a> From<&'a FeedAuthor> for Author<'a> {
    fn from(author: &'a FeedAuthor) -> Self {
        Self {
            name: &author.name,
            url: author.url.as_deref(),
        }
    }
}

impl<'a> From<&'a FeedEnclosure> for Attachment<'a> {
    fn from(enclosure: &'a FeedEnclosure) -> Self {
        Self {
            url: &enclosure.url,
            mime_type: &enclosure.mime_type,
            size_in_bytes: enclosure.length,
        }
    }
}

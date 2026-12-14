use crate::{Feed, FeedAuthor, FeedError, FeedItem, validation};

const ATOM: &str = "http://www.w3.org/2005/Atom";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const CONTENT: &str = "http://purl.org/rss/1.0/modules/content/";

pub(crate) fn rss(feed: &Feed) -> Result<String, FeedError> {
    validation::required("feed.description", &feed.description)?;
    let mut attributes = vec![("version", "2.0")];
    if feed.self_url.is_some() {
        attributes.push(("xmlns:atom", ATOM));
    }
    if feed.items.iter().any(|item| {
        let authors = rss_authors(feed, item);
        authors.len() > 1 || authors.iter().any(|author| author.email.is_none())
    }) {
        attributes.push(("xmlns:dc", DC));
    }
    if feed.items.iter().any(|item| item.content_html.is_some()) {
        attributes.push(("xmlns:content", CONTENT));
    }

    let mut xml = Xml::new();
    xml.start("rss", &attributes);
    xml.start("channel", &[]);
    xml.element("title", &feed.title);
    xml.element("link", &feed.link);
    xml.element("description", &feed.description);
    xml.optional("language", feed.language.as_deref());
    xml.optional("copyright", feed.copyright.as_deref());
    if let Some(self_url) = &feed.self_url {
        xml.empty(
            "atom:link",
            &[
                ("href", self_url),
                ("rel", "self"),
                ("type", "application/rss+xml"),
            ],
        );
    }
    if let Some(icon) = &feed.icon {
        xml.start("image", &[]);
        xml.element("url", icon);
        xml.element("title", &feed.title);
        xml.element("link", &feed.link);
        xml.end("image");
    }
    if let Some(updated) = feed.update_time() {
        xml.element("lastBuildDate", &updated.to_rfc2822());
    }
    for item in &feed.items {
        validation::rss_guid(&item.id)?;
        if item.guid_is_permalink {
            validation::url("item.id", &item.id)?;
        }
        rss_item(&mut xml, item, rss_authors(feed, item));
    }
    xml.end("channel");
    xml.end("rss");
    Ok(xml.output)
}

fn rss_authors<'a>(feed: &'a Feed, item: &'a FeedItem) -> &'a [FeedAuthor] {
    if item.authors.is_empty() {
        &feed.authors
    } else {
        &item.authors
    }
}

fn rss_item(xml: &mut Xml, item: &FeedItem, authors: &[FeedAuthor]) {
    xml.start("item", &[]);
    xml.element("title", &item.title);
    xml.element("link", &item.link);
    if let Some(plain) = item.summary.as_deref().or(item.content_text.as_deref()) {
        let html_safe = escape_html(plain);
        xml.element("description", &html_safe);
    }
    xml.optional("content:encoded", item.content_html.as_deref());
    let permalink = if item.guid_is_permalink { "true" } else { "false" };
    xml.text_element("guid", &item.id, &[("isPermaLink", permalink)]);
    if let Some(published) = item.published {
        xml.element("pubDate", &published.to_rfc2822());
    }
    // RSS allows a single author element. Credit remaining authors by name.
    let mut wrote_author = false;
    for author in authors {
        if let Some(email) = &author.email
            && !wrote_author
        {
            let name = author.name.split_whitespace().collect::<Vec<_>>().join(" ");
            let name = name.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)");
            xml.element("author", &format!("{email} ({name})"));
            wrote_author = true;
        } else {
            xml.element("dc:creator", &author.name);
        }
    }
    for category in &item.categories {
        xml.element("category", category);
    }
    // Use one enclosure for compatibility with RSS validators and readers.
    if let Some(enclosure) = item.enclosures.first() {
        xml.empty(
            "enclosure",
            &[
                ("url", &enclosure.url),
                ("length", &enclosure.length.to_string()),
                ("type", &enclosure.mime_type),
            ],
        );
    }
    xml.end("item");
}

pub(crate) fn atom(feed: &Feed) -> Result<String, FeedError> {
    let id = feed
        .id
        .as_deref()
        .or(feed.self_url.as_deref())
        .unwrap_or(&feed.link);
    validation::atom_id("feed.id", id)?;
    let updated = feed.update_time().ok_or(FeedError::MissingTimestamp)?;
    if feed.authors.is_empty() && feed.items.is_empty() {
        return Err(FeedError::MissingAuthor);
    }

    let mut attributes = vec![("xmlns", ATOM)];
    if let Some(language) = &feed.language {
        attributes.push(("xml:lang", language));
    }
    let mut xml = Xml::new();
    xml.start("feed", &attributes);
    xml.element("id", id);
    xml.element("title", &feed.title);
    xml.optional(
        "subtitle",
        Some(feed.description.as_str()).filter(|value| validation::has_text(value)),
    );
    xml.empty("link", &[("rel", "alternate"), ("href", &feed.link)]);
    if let Some(self_url) = &feed.self_url {
        xml.empty(
            "link",
            &[
                ("rel", "self"),
                ("type", "application/atom+xml"),
                ("href", self_url),
            ],
        );
    }
    xml.element("updated", &updated.to_rfc3339());
    xml.optional("icon", feed.icon.as_deref());
    xml.optional("rights", feed.copyright.as_deref());
    for author in &feed.authors {
        atom_author(&mut xml, author);
    }
    for item in &feed.items {
        atom_entry(&mut xml, item, !feed.authors.is_empty())?;
    }
    xml.end("feed");
    Ok(xml.output)
}

fn atom_entry(xml: &mut Xml, item: &FeedItem, has_feed_author: bool) -> Result<(), FeedError> {
    validation::atom_id("item.id", &item.id)?;
    let updated = item
        .updated
        .or(item.published)
        .ok_or(FeedError::MissingTimestamp)?;
    if !has_feed_author && item.authors.is_empty() {
        return Err(FeedError::MissingAuthor);
    }

    xml.start("entry", &[]);
    xml.element("id", &item.id);
    xml.element("title", &item.title);
    xml.element("updated", &updated.to_rfc3339());
    if let Some(published) = item.published {
        xml.element("published", &published.to_rfc3339());
    }
    xml.empty("link", &[("rel", "alternate"), ("href", &item.link)]);
    xml.optional("summary", item.summary.as_deref());
    if let Some(html) = &item.content_html {
        xml.text_element("content", html, &[("type", "html")]);
    } else if let Some(text) = &item.content_text {
        xml.text_element("content", text, &[("type", "text")]);
    }
    for author in &item.authors {
        atom_author(xml, author);
    }
    for term in &item.categories {
        xml.empty("category", &[("term", term)]);
    }
    for enclosure in &item.enclosures {
        xml.empty(
            "link",
            &[
                ("rel", "enclosure"),
                ("href", &enclosure.url),
                ("type", &enclosure.mime_type),
                ("length", &enclosure.length.to_string()),
            ],
        );
    }
    xml.end("entry");
    Ok(())
}

fn atom_author(xml: &mut Xml, author: &FeedAuthor) {
    xml.start("author", &[]);
    xml.element("name", &author.name);
    xml.optional("uri", author.url.as_deref());
    xml.optional("email", author.email.as_deref());
    xml.end("author");
}

fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// Element and attribute names are static renderer constants. All values pass through escaping.
struct Xml {
    output: String,
}

impl Xml {
    fn new() -> Self {
        Self {
            output: String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"),
        }
    }

    fn start(&mut self, name: &str, attributes: &[(&str, &str)]) {
        self.open(name, attributes);
        self.output.push('>');
    }

    fn empty(&mut self, name: &str, attributes: &[(&str, &str)]) {
        self.open(name, attributes);
        self.output.push_str("/>");
    }

    fn open(&mut self, name: &str, attributes: &[(&str, &str)]) {
        self.output.push('<');
        self.output.push_str(name);
        for (name, value) in attributes {
            self.output.push(' ');
            self.output.push_str(name);
            self.output.push_str("=\"");
            self.escape(value);
            self.output.push('"');
        }
    }

    fn end(&mut self, name: &str) {
        self.output.push_str("</");
        self.output.push_str(name);
        self.output.push('>');
    }

    fn element(&mut self, name: &str, value: &str) {
        self.text_element(name, value, &[]);
    }

    fn optional(&mut self, name: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.element(name, value);
        }
    }

    fn text_element(&mut self, name: &str, value: &str, attributes: &[(&str, &str)]) {
        self.start(name, attributes);
        self.escape(value);
        self.end(name);
    }

    fn escape(&mut self, value: &str) {
        for character in value
            .chars()
            .filter(|character| validation::xml_character(*character))
        {
            let reference = match character {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\'' => "&apos;",
                '\t' => "&#9;",
                '\n' => "&#10;",
                '\r' => "&#13;",
                other => {
                    self.output.push(other);
                    continue;
                }
            };
            self.output.push_str(reference);
        }
    }
}

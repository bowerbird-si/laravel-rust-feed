//! Check the serialized syndication documents with independent XML and JSON parsers.

use laravel_rust_feed::{Feed, FeedAuthor, FeedEnclosure, FeedError, FeedFormat, FeedItem, FeedTimestamp};
use roxmltree::{Document, Node};
use serde_json::{Value, json};

const ATOM: &str = "http://www.w3.org/2005/Atom";
const CONTENT: &str = "http://purl.org/rss/1.0/modules/content/";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const HOME: &str = "https://example.com";
const ENTRY_URL: &str = "https://example.com/first?a=1&b=2";
const ENTRY_ID: &str = "tag:example.com,2026:first";
const MEDIA: &str = "https://example.test/first.mp3?a=1&b=2";
const ICON: &str = "https://example.com/icon.png";
const HTML: &str = "<p>A &amp; B 'quoted' \"twice\" ]]> 📰</p>";
const CATEGORY: &str = "A & B < C > D \"quoted\" and 'quoted'\r\n\t";

#[allow(clippy::expect_used)]
fn sample() -> Feed {
    let published = FeedTimestamp::from_ymd_hms(2000, 2, 29, 1, 2, 3).expect("fixture publication date");
    let updated = FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0).expect("fixture update date");
    let author = FeedAuthor::new("News team")
        .with_email(["editor", "example.com"].join("@"))
        .with_url("https://example.com/about");
    let item = FeedItem::new(ENTRY_ID, "First & <update>\0", ENTRY_URL)
        .with_summary("Summary\r\nNext line")
        .with_content_html(format!("{HTML}\u{b}\u{fffe}"))
        .with_content_text("A plain update")
        .with_published(published)
        .with_updated(updated)
        .with_author(author)
        .with_author(FeedAuthor::new("Production team"))
        .with_category(CATEGORY)
        .with_enclosure(FeedEnclosure::new(MEDIA, 123, "audio/mpeg"))
        .with_enclosure(FeedEnclosure::new(
            "https://example.test/first.ogg",
            456,
            "audio/ogg",
        ));
    Feed::new("News", HOME, "Updates & announcements")
        .with_language("nl")
        .with_icon(ICON)
        .with_copyright("Example publication")
        .with_author(FeedAuthor::new("Editorial team"))
        .add_item(item)
}

fn child<'a, 'input>(node: Node<'a, 'input>, namespace: Option<&str>, name: &str) -> Node<'a, 'input> {
    let mut matching = node.children().filter(|child| {
        child.is_element() && child.tag_name().namespace() == namespace && child.tag_name().name() == name
    });
    let Some(element) = matching.next() else {
        panic!("missing {name} element");
    };
    assert!(matching.next().is_none(), "multiple {name} elements");
    element
}

#[test]
fn rss_has_required_elements_namespaces_and_dates() {
    let self_url = "https://example.com/feed.xml?view=full&language=nl";
    let rss = sample().with_self_url(self_url).render(FeedFormat::Rss).unwrap();
    assert!(rss.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    let doc = Document::parse(&rss).unwrap();
    let root = doc.root_element();
    assert!(root.has_tag_name("rss"));
    assert_eq!(root.attribute("version"), Some("2.0"));
    assert_eq!(root.lookup_namespace_uri(Some("atom")), Some(ATOM));
    assert_eq!(root.lookup_namespace_uri(Some("dc")), Some(DC));
    assert_eq!(root.lookup_namespace_uri(Some("content")), Some(CONTENT));

    let channel = child(root, None, "channel");
    for (name, value) in [
        ("title", "News"),
        ("link", HOME),
        ("description", "Updates & announcements"),
        ("lastBuildDate", "Mon, 14 Dec 2026 12:00:00 +0000"),
        ("language", "nl"),
        ("copyright", "Example publication"),
    ] {
        assert_eq!(child(channel, None, name).text(), Some(value));
    }
    let self_link = child(channel, Some(ATOM), "link");
    assert_eq!(self_link.attribute("rel"), Some("self"));
    assert_eq!(self_link.attribute("type"), Some("application/rss+xml"));
    assert_eq!(self_link.attribute("href"), Some(self_url));
    let image = child(channel, None, "image");
    assert_eq!(child(image, None, "url").text(), Some(ICON));
    assert_eq!(child(image, None, "title").text(), Some("News"));
    assert_eq!(child(image, None, "link").text(), Some(HOME));

    let entry = child(channel, None, "item");
    assert_eq!(child(entry, None, "title").text(), Some("First & <update>"));
    assert_eq!(child(entry, None, "link").text(), Some(ENTRY_URL));
    assert_eq!(
        child(entry, None, "description").text(),
        Some("Summary\r\nNext line")
    );
    assert_eq!(child(entry, Some(CONTENT), "encoded").text(), Some(HTML));
    assert_eq!(child(entry, None, "category").text(), Some(CATEGORY));
    let guid = child(entry, None, "guid");
    assert_eq!(guid.attribute("isPermaLink"), Some("false"));
    assert_eq!(guid.text(), Some(ENTRY_ID));
    assert_eq!(
        child(entry, None, "pubDate").text(),
        Some("Tue, 29 Feb 2000 01:02:03 +0000")
    );
    let email_author = ["editor", "example.com (News team)"].join("@");
    assert_eq!(child(entry, None, "author").text(), Some(email_author.as_str()));
    assert_eq!(child(entry, Some(DC), "creator").text(), Some("Production team"));
    let enclosure = child(entry, None, "enclosure");
    assert_eq!(enclosure.attribute("url"), Some(MEDIA));
    assert_eq!(enclosure.attribute("type"), Some("audio/mpeg"));
    assert_eq!(enclosure.attribute("length"), Some("123"));
}

#[test]
fn rss_optional_namespaces_and_dates_are_omitted_when_unused() {
    let feed = Feed::new("News", HOME, "Site news").add_item(
        FeedItem::new(ENTRY_URL, "First post", ENTRY_URL)
            .with_guid_is_permalink(true)
            .with_content_text("The whole entry"),
    );
    let rss = feed.render_rss().unwrap();
    let doc = Document::parse(&rss).unwrap();
    let root = doc.root_element();
    for prefix in ["atom", "content", "dc"] {
        assert_eq!(root.lookup_namespace_uri(Some(prefix)), None);
    }
    assert!(
        !doc.descendants()
            .any(|node| node.has_tag_name("lastBuildDate") || node.has_tag_name("pubDate"))
    );
    let entry = child(child(root, None, "channel"), None, "item");
    let guid = child(entry, None, "guid");
    assert_eq!(guid.attribute("isPermaLink"), Some("true"));
    assert_eq!(guid.text(), Some(ENTRY_URL));
    assert_eq!(child(entry, None, "description").text(), Some("The whole entry"));
}

#[test]
fn rss_inherits_feed_author_and_uses_explicit_build_date() {
    let mut feed = sample().with_updated(FeedTimestamp::from_unix_secs(0).unwrap());
    feed.items[0].authors.clear();
    let rss = feed.render_rss().unwrap();
    let doc = Document::parse(&rss).unwrap();
    let channel = child(doc.root_element(), None, "channel");
    assert_eq!(
        child(channel, None, "lastBuildDate").text(),
        Some("Thu, 01 Jan 1970 00:00:00 +0000")
    );
    let entry = child(channel, None, "item");
    assert_eq!(child(entry, Some(DC), "creator").text(), Some("Editorial team"));
    assert!(!entry.children().any(|node| node.has_tag_name("author")));
}

#[test]
fn atom_has_rfc_4287_constructs_and_preserves_escaped_values() {
    let self_url = "https://example.com/atom.xml?x=1&y=2";
    let atom = sample().with_self_url(self_url).render(FeedFormat::Atom).unwrap();
    assert!(atom.contains("&amp;amp;"));
    assert!(atom.contains("&quot;quoted&quot; and &apos;quoted&apos;&#13;&#10;&#9;"));
    assert!(!atom.contains("]]>"));
    let doc = Document::parse(&atom).unwrap();
    let root = doc.root_element();
    assert!(root.has_tag_name((ATOM, "feed")));
    assert_eq!(
        root.attribute(("http://www.w3.org/XML/1998/namespace", "lang")),
        Some("nl")
    );
    for (name, value) in [
        ("id", self_url),
        ("title", "News"),
        ("subtitle", "Updates & announcements"),
        ("updated", "2026-12-14T12:00:00Z"),
        ("icon", ICON),
        ("rights", "Example publication"),
    ] {
        assert_eq!(child(root, Some(ATOM), name).text(), Some(value));
    }
    let mut links = root.children().filter(|node| node.has_tag_name((ATOM, "link")));
    let site_link = links.next().unwrap();
    assert_eq!(site_link.attribute("rel"), Some("alternate"));
    assert_eq!(site_link.attribute("href"), Some(HOME));
    let self_link = links.next().unwrap();
    assert_eq!(self_link.attribute("rel"), Some("self"));
    assert_eq!(self_link.attribute("type"), Some("application/atom+xml"));
    assert_eq!(self_link.attribute("href"), Some(self_url));
    assert!(links.next().is_none());

    let entry = child(root, Some(ATOM), "entry");
    assert_eq!(child(entry, Some(ATOM), "id").text(), Some(ENTRY_ID));
    assert_eq!(child(entry, Some(ATOM), "title").text(), Some("First & <update>"));
    assert_eq!(
        child(entry, Some(ATOM), "updated").text(),
        Some("2026-12-14T12:00:00Z")
    );
    assert_eq!(
        child(entry, Some(ATOM), "published").text(),
        Some("2000-02-29T01:02:03Z")
    );
    assert_eq!(
        child(entry, Some(ATOM), "summary").text(),
        Some("Summary\r\nNext line")
    );
    let content = child(entry, Some(ATOM), "content");
    assert_eq!(content.attribute("type"), Some("html"));
    assert_eq!(content.text(), Some(HTML));
    assert_eq!(
        child(entry, Some(ATOM), "category").attribute("term"),
        Some(CATEGORY)
    );
    let mut authors = entry
        .children()
        .filter(|node| node.has_tag_name((ATOM, "author")));
    let author = authors.next().unwrap();
    assert_eq!(child(author, Some(ATOM), "name").text(), Some("News team"));
    assert_eq!(
        child(author, Some(ATOM), "uri").text(),
        Some("https://example.com/about")
    );
    let email = ["editor", "example.com"].join("@");
    assert_eq!(child(author, Some(ATOM), "email").text(), Some(email.as_str()));
    assert_eq!(
        child(authors.next().unwrap(), Some(ATOM), "name").text(),
        Some("Production team")
    );
    assert!(authors.next().is_none());

    let mut links = entry.children().filter(|node| node.has_tag_name((ATOM, "link")));
    let alternate = links.next().unwrap();
    assert_eq!(alternate.attribute("rel"), Some("alternate"));
    assert_eq!(alternate.attribute("href"), Some(ENTRY_URL));
    let enclosure = links.next().unwrap();
    assert_eq!(enclosure.attribute("rel"), Some("enclosure"));
    assert_eq!(enclosure.attribute("href"), Some(MEDIA));
    assert_eq!(enclosure.attribute("type"), Some("audio/mpeg"));
    assert_eq!(enclosure.attribute("length"), Some("123"));
    assert_eq!(links.next().unwrap().attribute("length"), Some("456"));
    assert!(links.next().is_none());
}

#[test]
fn atom_uses_entry_published_fallback_and_accepts_entry_only_authors() {
    let mut feed = Feed::new("News", HOME, "").with_id("urn:example:news");
    let older = FeedTimestamp::from_unix_secs(0).unwrap();
    let newer = FeedTimestamp::from_unix_secs(1).unwrap();
    let item = FeedItem::new(ENTRY_ID, "First post", ENTRY_URL)
        .with_published(newer)
        .with_content_text("Plain")
        .with_author(FeedAuthor::new("Editorial team"));
    feed.push_item(item).push_item(
        FeedItem::new(
            "tag:example.com,2026:second",
            "Second post",
            "https://example.com/second",
        )
        .with_updated(older)
        .with_author(FeedAuthor::new("News team")),
    );
    let atom = feed.render_atom().unwrap();
    let doc = Document::parse(&atom).unwrap();
    let root = doc.root_element();
    assert_eq!(child(root, Some(ATOM), "id").text(), Some("urn:example:news"));
    assert_eq!(
        child(root, Some(ATOM), "updated").text(),
        Some("1970-01-01T00:00:01Z")
    );
    let mut entries = root.children().filter(|node| node.has_tag_name((ATOM, "entry")));
    let first = entries.next().unwrap();
    assert_eq!(
        child(first, Some(ATOM), "updated").text(),
        child(first, Some(ATOM), "published").text()
    );
    let content = child(first, Some(ATOM), "content");
    assert_eq!(content.attribute("type"), Some("text"));
    assert_eq!(content.text(), Some("Plain"));
    assert_eq!(
        child(entries.next().unwrap(), Some(ATOM), "updated").text(),
        Some("1970-01-01T00:00:00Z")
    );
    assert!(
        !root
            .children()
            .any(|node| node.has_tag_name((ATOM, "subtitle")) || node.has_tag_name((ATOM, "author")))
    );
}

#[test]
fn atom_requires_timestamps_authors_and_absolute_identifiers() {
    let updated = FeedTimestamp::from_unix_secs(0).unwrap();
    let feed = Feed::new("News", HOME, "");
    assert!(matches!(feed.render_atom(), Err(FeedError::MissingTimestamp)));

    let feed = feed.with_updated(updated);
    assert!(matches!(feed.render_atom(), Err(FeedError::MissingAuthor)));
    let item = FeedItem::new(ENTRY_ID, "First post", ENTRY_URL);
    let no_author = feed.clone().add_item(item.clone().with_published(updated));
    assert!(matches!(no_author.render_atom(), Err(FeedError::MissingAuthor)));

    let feed = feed.with_author(FeedAuthor::new("Editorial team"));
    assert!(matches!(
        feed.clone().add_item(item.clone()).render_atom(),
        Err(FeedError::MissingTimestamp)
    ));
    let mut feed = feed.add_item(item.with_published(updated));
    let atom = feed.render_atom().unwrap();
    let doc = Document::parse(&atom).unwrap();
    assert_eq!(child(doc.root_element(), Some(ATOM), "id").text(), Some(HOME));

    feed.items[0].id = "relative".into();
    assert!(matches!(
        feed.render_atom(),
        Err(FeedError::InvalidAtomId("item.id"))
    ));
    feed.id = Some("https:///no-host".into());
    assert!(matches!(
        feed.render_atom(),
        Err(FeedError::InvalidAtomId("feed.id"))
    ));
}

#[test]
fn json_feed_matches_the_1_1_shape_and_uses_unsigned_byte_sizes() {
    let feed_url = "https://example.com/feed.json";
    let mut feed = sample().with_self_url(feed_url);
    feed.items[0].enclosures[1].length = u64::MAX;
    let document: Value = serde_json::from_str(&feed.render(FeedFormat::Json).unwrap()).unwrap();
    assert_eq!(
        document,
        json!({
            "version": "https://jsonfeed.org/version/1.1",
            "title": "News",
            "home_page_url": HOME,
            "feed_url": feed_url,
            "description": "Updates & announcements",
            "language": "nl",
            "icon": ICON,
            "authors": [{ "name": "Editorial team" }],
            "items": [{
                "id": ENTRY_ID,
                "url": ENTRY_URL,
                "title": "First & <update>\u{0}",
                "summary": "Summary\r\nNext line",
                "content_html": format!("{HTML}\u{b}\u{fffe}"),
                "content_text": "A plain update",
                "date_published": "2000-02-29T01:02:03Z",
                "date_modified": "2026-12-14T12:00:00Z",
                "authors": [
                    { "name": "News team", "url": "https://example.com/about" },
                    { "name": "Production team" }
                ],
                "tags": [CATEGORY],
                "attachments": [
                    { "url": MEDIA, "mime_type": "audio/mpeg", "size_in_bytes": 123 },
                    { "url": "https://example.test/first.ogg", "mime_type": "audio/ogg", "size_in_bytes": u64::MAX }
                ]
            }]
        })
    );
}

#[test]
fn json_supplies_text_content_for_summary_and_link_only_entries() {
    let mut feed = Feed::new("News", HOME, "");
    let item = FeedItem::new("first", "First post", ENTRY_URL);
    feed.push_item(item.clone()).push_item(
        FeedItem::new("second", "Second post", "https://example.com/second").with_summary("Summary"),
    );
    let document: Value = serde_json::from_str(&feed.render_json().unwrap()).unwrap();
    assert_eq!(document["language"], "en");
    assert_eq!(document["items"][0]["content_text"], "");
    assert_eq!(document["items"][1]["content_text"], "Summary");
    assert!(document["items"][0].get("content_html").is_none());
    assert!(document.get("description").is_none());
    assert!(document.get("feed_url").is_none());
    assert!(document.get("authors").is_none());

    feed.items.clear();
    feed.language = None;
    let empty: Value = serde_json::from_str(&feed.render_json().unwrap()).unwrap();
    assert_eq!(empty["items"], json!([]));
    assert!(empty.get("language").is_none());

    feed.push_item(item.clone()).push_item(item);
    assert!(matches!(feed.render_json(), Err(FeedError::DuplicateItemId)));
}

#[test]
fn timestamps_match_known_unix_gregorian_and_weekday_values() {
    for (epoch, fields, rfc3339, rfc2822) in [
        (
            0,
            (1970, 1, 1, 0, 0, 0),
            "1970-01-01T00:00:00Z",
            "Thu, 01 Jan 1970 00:00:00 +0000",
        ),
        (
            951_782_400,
            (2000, 2, 29, 0, 0, 0),
            "2000-02-29T00:00:00Z",
            "Tue, 29 Feb 2000 00:00:00 +0000",
        ),
        (
            4_107_542_400,
            (2100, 3, 1, 0, 0, 0),
            "2100-03-01T00:00:00Z",
            "Mon, 01 Mar 2100 00:00:00 +0000",
        ),
        (
            1_797_249_600,
            (2026, 12, 14, 12, 0, 0),
            "2026-12-14T12:00:00Z",
            "Mon, 14 Dec 2026 12:00:00 +0000",
        ),
        (
            253_402_300_799,
            (9999, 12, 31, 23, 59, 59),
            "9999-12-31T23:59:59Z",
            "Fri, 31 Dec 9999 23:59:59 +0000",
        ),
    ] {
        let (year, month, day, hour, minute, second) = fields;
        let timestamp = FeedTimestamp::from_ymd_hms(year, month, day, hour, minute, second).unwrap();
        assert_eq!(timestamp, FeedTimestamp::from_unix_secs(epoch).unwrap());
        assert_eq!(timestamp.unix_secs(), epoch);
        assert_eq!(timestamp.to_rfc3339(), rfc3339);
        assert_eq!(timestamp.to_rfc2822(), rfc2822);
    }
}

#[test]
fn timestamp_rejects_invalid_calendar_and_clock_values() {
    for (year, month, day, hour, minute, second) in [
        (i32::MIN, 1, 1, 0, 0, 0),
        (1969, 12, 31, 23, 59, 59),
        (10000, 1, 1, 0, 0, 0),
        (2000, 0, 1, 0, 0, 0),
        (2000, 13, 1, 0, 0, 0),
        (2000, 1, 0, 0, 0, 0),
        (2000, 2, 30, 0, 0, 0),
        (2100, 2, 29, 0, 0, 0),
        (2000, 4, 31, 0, 0, 0),
        (2000, 1, 1, 24, 0, 0),
        (2000, 1, 1, 0, 60, 0),
        (2000, 1, 1, 0, 0, 60),
    ] {
        assert!(matches!(
            FeedTimestamp::from_ymd_hms(year, month, day, hour, minute, second),
            Err(FeedError::InvalidTimestamp)
        ));
    }
    for seconds in [i64::MIN, -1, 253_402_300_800, i64::MAX] {
        assert!(matches!(
            FeedTimestamp::from_unix_secs(seconds),
            Err(FeedError::InvalidTimestamp)
        ));
    }
}

#[test]
fn invalid_urls_fail_across_formats_and_url_fields() {
    for url in [
        "javascript:alert(0)",
        "data:text/plain,news",
        "/news",
        "//example.com/news",
        "https://",
        "https:///news",
        "http://?q=1",
        "http://:443/path",
        "http://editor@/news",
        "http://example.com:bad/news",
        "https://example.com:65536",
        "https://example.com/a b",
        "https://example.com/a\nb",
        "https://example.com/a\u{7f}b",
        "https://example.com/a%xx",
        "https://\\example.com",
        "https://[bad-address]",
    ] {
        let invalid = Feed::new("News", url, "Site news");
        for format in [FeedFormat::Rss, FeedFormat::Atom, FeedFormat::Json] {
            assert!(
                matches!(invalid.render(format), Err(FeedError::InvalidUrl("feed.link"))),
                "{url:?}"
            );
        }
    }

    let mut feed = sample().with_self_url("/feed");
    assert!(matches!(
        feed.render_rss(),
        Err(FeedError::InvalidUrl("feed.self_url"))
    ));
    feed.self_url = None;
    feed.icon = Some("/icon".into());
    assert!(matches!(
        feed.render_atom(),
        Err(FeedError::InvalidUrl("feed.icon"))
    ));
    feed.icon = None;
    feed.items[0].link = "/first".into();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::InvalidUrl("item.link"))
    ));
    feed.items[0].link = ENTRY_URL.into();
    feed.items[0].authors[0].url = Some("/about".into());
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::InvalidUrl("author.url"))
    ));
    feed.items[0].authors[0].url = None;
    feed.items[0].enclosures[0].url = "/audio".into();
    assert!(matches!(
        feed.render_rss(),
        Err(FeedError::InvalidUrl("enclosure.url"))
    ));
    feed.items[0].enclosures.clear();
    feed.items[0].guid_is_permalink = true;
    assert!(matches!(feed.render_rss(), Err(FeedError::InvalidUrl("item.id"))));

    for url in [
        "http://example.com",
        "HTTPS://example.test:8443/path",
        "https://[2001:db8::1]:443/",
        ENTRY_URL,
    ] {
        assert!(Feed::new("News", url, "Site news").render_json().is_ok(), "{url}");
    }
}

#[test]
fn blank_required_fields_and_malformed_email_are_rejected() {
    let mut feed = sample();
    feed.description.clear();
    assert!(matches!(
        feed.render_rss(),
        Err(FeedError::MissingField("feed.description"))
    ));
    assert!(feed.render_atom().is_ok());
    assert!(feed.render_json().is_ok());
    feed.title = "\0 \t".into();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::MissingField("feed.title"))
    ));
    feed.title = "News".into();
    feed.link.clear();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::MissingField("feed.link"))
    ));
    feed.link = HOME.into();
    feed.items[0].title.clear();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::MissingField("item.title"))
    ));
    feed.items[0].title = "First post".into();
    feed.items[0].id.clear();
    assert!(matches!(
        feed.render_atom(),
        Err(FeedError::MissingField("item.id"))
    ));
    feed.items[0].id = ENTRY_ID.into();
    feed.items[0].link.clear();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::MissingField("item.link"))
    ));
    feed.items[0].link = ENTRY_URL.into();
    feed.items[0].enclosures[0].mime_type = " ".into();
    assert!(matches!(
        feed.render_atom(),
        Err(FeedError::MissingField("enclosure.mime_type"))
    ));
    feed.items[0].enclosures.clear();
    feed.authors[0].name.clear();
    assert!(matches!(
        feed.render_json(),
        Err(FeedError::MissingField("author.name"))
    ));
    feed.authors[0].name = "News team".into();
    for email in [
        "editor",
        "editor@",
        "@example.com",
        "editor @example.com",
        "editor@@example.com",
        "editor@example..com",
    ] {
        feed.authors[0].email = Some(email.into());
        assert!(matches!(feed.render_atom(), Err(FeedError::InvalidEmail)));
    }
}

#[test]
fn url_atom_id_mime_language_rss_description_and_guid_regressions() {
    let ts = FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0).unwrap();

    // Malformed URLs with multiple fragments or stray brackets are rejected.
    for bad_url in [
        "https://example.com/a#b#c",
        "https://example.com/a[1]",
        "https://example.com/a?x=[1]",
        "https://example.com/a#b[1]",
    ] {
        let feed = Feed::new("News", bad_url, "Site news");
        assert!(
            matches!(feed.render_rss(), Err(FeedError::InvalidUrl("feed.link"))),
            "accepted bad URL {bad_url}"
        );
    }

    // Valid IPv6 URL and file:/// Atom ID still pass.
    assert!(
        Feed::new("News", "https://[2001:db8::1]:8443/feed#top", "Site news")
            .render_rss()
            .is_ok()
    );
    assert!(
        Feed::new("News", HOME, "Site news")
            .with_author(FeedAuthor::new("Editorial team"))
            .with_updated(ts)
            .with_id("file:///path/to/item")
            .render_atom()
            .is_ok()
    );

    // Malformed Atom IDs with brackets or multiple fragments are rejected.
    for bad_id in [
        "tag:example.com,2026:post[1]",
        "urn:example:item#a#b",
        "https://example.com/a#b#c",
    ] {
        let feed = Feed::new("News", HOME, "Site news")
            .with_author(FeedAuthor::new("Editorial team"))
            .with_updated(ts)
            .with_id(bad_id);
        assert!(
            matches!(feed.render_atom(), Err(FeedError::InvalidAtomId("feed.id"))),
            "accepted bad Atom ID {bad_id}"
        );
    }

    // Malformed MIME types are rejected across all formats.
    for bad_mime in [
        "audio",
        "audio/",
        "/mpeg",
        "audio/mpeg/extra",
        "audio/mpeg; badparam",
        "audio/ogg; codecs = opus",
        "audio/ogg; codecs=\"unterminated",
    ] {
        let item = FeedItem::new(ENTRY_ID, "Post", ENTRY_URL)
            .with_published(ts)
            .with_enclosure(FeedEnclosure::new(MEDIA, 10, bad_mime));
        let feed = Feed::new("News", HOME, "Site news")
            .with_author(FeedAuthor::new("Editorial team"))
            .add_item(item);
        assert!(
            matches!(feed.render_rss(), Err(FeedError::InvalidMimeType)),
            "accepted bad MIME {bad_mime}"
        );
        assert!(matches!(feed.render_atom(), Err(FeedError::InvalidMimeType)));
        assert!(matches!(feed.render_json(), Err(FeedError::InvalidMimeType)));
    }
    for good_mime in [
        "audio/ogg; codecs=\"opus\"",
        "application/example; p=\"a;b\"",
        "text/plain; charset=utf-8; note=\"escaped \\\"quote\\\"\"",
    ] {
        let parameterized_mime = FeedItem::new(ENTRY_ID, "Post", ENTRY_URL)
            .with_published(ts)
            .with_enclosure(FeedEnclosure::new(MEDIA, 10, good_mime));
        assert!(
            Feed::new("News", HOME, "Site news")
                .with_author(FeedAuthor::new("Editorial team"))
                .add_item(parameterized_mime)
                .render_rss()
                .is_ok(),
            "rejected valid MIME {good_mime}"
        );
    }

    // Malformed BCP 47 language tags are rejected; valid tags pass.
    for bad_lang in [
        "",
        "en_US",
        "-en",
        "en-",
        "en--US",
        "123",
        "en US",
        "x",
        "en-u",
        "i-foo",
        "en-u-ca-u-tz",
    ] {
        let feed = Feed::new("News", HOME, "Site news")
            .with_author(FeedAuthor::new("Editorial team"))
            .with_updated(ts)
            .with_language(bad_lang);
        assert!(
            matches!(feed.render_rss(), Err(FeedError::InvalidLanguage)),
            "accepted bad language {bad_lang}"
        );
        assert!(matches!(feed.render_atom(), Err(FeedError::InvalidLanguage)));
        assert!(matches!(feed.render_json(), Err(FeedError::InvalidLanguage)));
    }
    for good_lang in [
        "en",
        "en-US",
        "zh-Hant-TW",
        "es-419",
        "i-klingon",
        "en-u-ca-gregory",
        "x-custom-1",
    ] {
        let feed = Feed::new("News", HOME, "Site news")
            .with_author(FeedAuthor::new("Editorial team"))
            .with_updated(ts)
            .with_language(good_lang);
        assert!(feed.render_atom().is_ok(), "rejected valid language {good_lang}");
        assert!(feed.render_json().is_ok());
    }

    // RSS plain-text summary & content_text fallback are HTML-escaped so literal tags stay text.
    let html_like_summary = Feed::new("News", HOME, "Site news").add_item(
        FeedItem::new("item-1", "Post", ENTRY_URL).with_summary("Use <em>emphasis</em> & \"quotes\""),
    );
    let rss_xml = html_like_summary.render_rss().unwrap();
    let doc = Document::parse(&rss_xml).unwrap();
    let channel = child(doc.root_element(), None, "channel");
    let item = child(channel, None, "item");
    assert_eq!(
        child(item, None, "description").text(),
        Some("Use &lt;em&gt;emphasis&lt;/em&gt; &amp; &quot;quotes&quot;")
    );

    let html_like_text = Feed::new("News", HOME, "Site news").add_item(
        FeedItem::new("item-2", "Post", ENTRY_URL).with_content_text("Plain <script>alert(1)</script>"),
    );
    let rss_text_xml = html_like_text.render_rss().unwrap();
    let doc2 = Document::parse(&rss_text_xml).unwrap();
    let item2 = child(child(doc2.root_element(), None, "channel"), None, "item");
    assert_eq!(
        child(item2, None, "description").text(),
        Some("Plain &lt;script&gt;alert(1)&lt;/script&gt;")
    );

    // RSS rejects GUIDs containing characters that XML serialization would strip.
    let bad_guid_feed = Feed::new("News", HOME, "Site news")
        .add_item(FeedItem::new("ab", "First", ENTRY_URL))
        .add_item(FeedItem::new("a\0b", "Second", ENTRY_URL));
    assert!(matches!(
        bad_guid_feed.render_rss(),
        Err(FeedError::InvalidItemId)
    ));
}

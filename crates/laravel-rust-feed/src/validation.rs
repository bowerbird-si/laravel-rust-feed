use std::net::Ipv6Addr;

use crate::{Feed, FeedAuthor, FeedError};

pub(crate) fn feed(feed: &Feed) -> Result<(), FeedError> {
    required("feed.title", &feed.title)?;
    required("feed.link", &feed.link)?;
    url("feed.link", &feed.link)?;
    if let Some(value) = &feed.self_url {
        url("feed.self_url", value)?;
    }
    if let Some(value) = &feed.icon {
        url("feed.icon", value)?;
    }
    if let Some(language) = &feed.language
        && !valid_language_tag(language)
    {
        return Err(FeedError::InvalidLanguage);
    }
    for author in &feed.authors {
        validate_author(author)?;
    }
    for item in &feed.items {
        required("item.id", &item.id)?;
        required("item.title", &item.title)?;
        required("item.link", &item.link)?;
        url("item.link", &item.link)?;
        for author in &item.authors {
            validate_author(author)?;
        }
        for enclosure in &item.enclosures {
            url("enclosure.url", &enclosure.url)?;
            required("enclosure.mime_type", &enclosure.mime_type)?;
            if !valid_mime_type(&enclosure.mime_type) {
                return Err(FeedError::InvalidMimeType);
            }
        }
    }
    Ok(())
}

pub(crate) fn required(field: &'static str, value: &str) -> Result<(), FeedError> {
    if has_text(value) {
        Ok(())
    } else {
        Err(FeedError::MissingField(field))
    }
}

pub(crate) fn has_text(value: &str) -> bool {
    value
        .chars()
        .any(|character| xml_character(character) && !character.is_whitespace())
}

pub(crate) fn xml_character(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

pub(crate) fn rss_guid(value: &str) -> Result<(), FeedError> {
    if value.chars().all(xml_character) {
        Ok(())
    } else {
        Err(FeedError::InvalidItemId)
    }
}

pub(crate) fn url(field: &'static str, value: &str) -> Result<(), FeedError> {
    let (scheme, rest) = value.split_once("://").ok_or(FeedError::InvalidUrl(field))?;
    if !http_scheme(scheme) {
        return Err(FeedError::InvalidUrl(field));
    }
    if valid_authority_and_tail(rest, false) {
        Ok(())
    } else {
        Err(FeedError::InvalidUrl(field))
    }
}

pub(crate) fn atom_id(field: &'static str, value: &str) -> Result<(), FeedError> {
    let (scheme, rest) = value.split_once(':').ok_or(FeedError::InvalidAtomId(field))?;
    if http_scheme(scheme) {
        return url(field, value).map_err(|_| FeedError::InvalidAtomId(field));
    }

    let valid_scheme = scheme.starts_with(|character: char| character.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
        && !scheme.eq_ignore_ascii_case("javascript")
        && !scheme.eq_ignore_ascii_case("data");
    if !valid_scheme || rest.is_empty() {
        return Err(FeedError::InvalidAtomId(field));
    }

    let valid_body = if let Some(after_slashes) = rest.strip_prefix("//") {
        valid_authority_and_tail(after_slashes, true)
    } else {
        valid_path_query_fragment(rest)
    };
    if valid_body {
        Ok(())
    } else {
        Err(FeedError::InvalidAtomId(field))
    }
}

fn valid_authority_and_tail(rest: &str, allow_empty_authority: bool) -> bool {
    let split_at = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(split_at);
    let authority_ok = if authority.is_empty() {
        allow_empty_authority && !tail.is_empty()
    } else {
        iri_characters(authority, true) && valid_authority(authority)
    };
    authority_ok && valid_path_query_fragment(tail)
}

fn valid_path_query_fragment(tail: &str) -> bool {
    let (before_fragment, fragment) = match tail.split_once('#') {
        Some((before, frag)) => (before, Some(frag)),
        None => (tail, None),
    };
    if let Some(frag) = fragment
        && (frag.contains('#') || !iri_characters(frag, false))
    {
        return false;
    }
    let (path, query) = match before_fragment.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (before_fragment, None),
    };
    iri_characters(path, false) && query.is_none_or(|q| iri_characters(q, false))
}

fn http_scheme(scheme: &str) -> bool {
    scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
}

fn iri_characters(value: &str, allow_brackets: bool) -> bool {
    value.chars().all(|character| {
        xml_character(character)
            && !character.is_whitespace()
            && !character.is_control()
            && !matches!(character, '<' | '>' | '"' | '\\' | '^' | '{' | '}' | '|')
            && (allow_brackets || !matches!(character, '[' | ']'))
            && (character.is_ascii() || is_iri_ucschar(character))
    }) && value.match_indices('%').all(|(index, _)| {
        value
            .as_bytes()
            .get(index + 1..index + 3)
            .is_some_and(|escape| escape.iter().all(u8::is_ascii_hexdigit))
    })
}

fn is_iri_ucschar(ch: char) -> bool {
    let code = ch as u32;
    matches!(
        code,
        0xA0..=0xD7FF
            | 0xF900..=0xFDCF
            | 0xFDF0..=0xFFEF
            | 0x10000..=0x1FFFD
            | 0x20000..=0x2FFFD
            | 0x30000..=0x3FFFD
            | 0x40000..=0x4FFFD
            | 0x50000..=0x5FFFD
            | 0x60000..=0x6FFFD
            | 0x70000..=0x7FFFD
            | 0x80000..=0x8FFFD
            | 0x90000..=0x9FFFD
            | 0xA0000..=0xAFFFD
            | 0xB0000..=0xBFFFD
            | 0xC0000..=0xCFFFD
            | 0xD0000..=0xDFFFD
            | 0xE1000..=0xEFFFD
    )
}

fn valid_mime_type(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some(slash) = bytes.iter().position(|&b| b == b'/') else {
        return false;
    };
    if !is_http_token(&value[..slash]) {
        return false;
    }
    let mut pos = slash + 1;
    let subtype_start = pos;
    while pos < bytes.len() && is_http_tchar(bytes[pos]) {
        pos += 1;
    }
    if pos == subtype_start {
        return false;
    }

    while pos < bytes.len() {
        while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] != b';' {
            return false;
        }
        pos += 1;
        while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
            pos += 1;
        }
        let name_start = pos;
        while pos < bytes.len() && is_http_tchar(bytes[pos]) {
            pos += 1;
        }
        if pos == name_start || pos >= bytes.len() || bytes[pos] != b'=' {
            return false;
        }
        pos += 1;
        if pos >= bytes.len() {
            return false;
        }
        if bytes[pos] == b'"' {
            pos += 1;
            let mut closed = false;
            while pos < bytes.len() {
                let b = bytes[pos];
                if b == b'\\' {
                    pos += 1;
                    if pos >= bytes.len() || !is_quoted_pair_byte(bytes[pos]) {
                        return false;
                    }
                    pos += 1;
                } else if b == b'"' {
                    pos += 1;
                    closed = true;
                    break;
                } else if is_qdtext_byte(b) {
                    pos += 1;
                } else {
                    return false;
                }
            }
            if !closed {
                return false;
            }
        } else {
            let val_start = pos;
            while pos < bytes.len() && is_http_tchar(bytes[pos]) {
                pos += 1;
            }
            if pos == val_start {
                return false;
            }
        }
    }
    true
}

fn is_http_tchar(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

fn is_qdtext_byte(b: u8) -> bool {
    matches!(b, b'\t' | b' ' | 0x21 | 0x23..=0x5B | 0x5D..=0x7E | 0x80..=0xFF)
}

fn is_quoted_pair_byte(b: u8) -> bool {
    matches!(b, b'\t' | b' ' | 0x21..=0x7E | 0x80..=0xFF)
}

fn is_http_token(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(is_http_tchar)
}

fn valid_language_tag(value: &str) -> bool {
    const GRANDFATHERED: &[&str] = &[
        "en-GB-oed",
        "i-ami",
        "i-bnn",
        "i-default",
        "i-enochian",
        "i-hak",
        "i-klingon",
        "i-lux",
        "i-mingo",
        "i-navajo",
        "i-pwn",
        "i-tao",
        "i-tay",
        "i-tsu",
        "sgn-BE-FR",
        "sgn-BE-NL",
        "sgn-CH-DE",
        "art-lojban",
        "cel-gaulish",
        "no-bok",
        "no-nyn",
        "zh-guoyu",
        "zh-hakka",
        "zh-min",
        "zh-min-nan",
        "zh-xiang",
    ];
    if GRANDFATHERED.iter().any(|tag| tag.eq_ignore_ascii_case(value)) {
        return true;
    }

    let parts: Vec<&str> = value.split('-').collect();
    if parts.is_empty() || parts.iter().any(|p| p.is_empty()) {
        return false;
    }

    let is_alpha = |s: &str| s.bytes().all(|b| b.is_ascii_alphabetic());
    let is_alnum = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric());
    let is_digit = |s: &str| s.bytes().all(|b| b.is_ascii_digit());

    if parts[0].eq_ignore_ascii_case("x") {
        return parts.len() >= 2
            && parts[1..]
                .iter()
                .all(|p| (1..=8).contains(&p.len()) && is_alnum(p));
    }

    let lang = parts[0];
    if !is_alpha(lang) || !(2..=8).contains(&lang.len()) {
        return false;
    }
    let mut i = 1;

    if lang.len() <= 3 {
        let mut extlangs = 0;
        while i < parts.len() && extlangs < 3 && parts[i].len() == 3 && is_alpha(parts[i]) {
            i += 1;
            extlangs += 1;
        }
    }

    if i < parts.len() && parts[i].len() == 4 && is_alpha(parts[i]) {
        i += 1;
    }

    if i < parts.len()
        && ((parts[i].len() == 2 && is_alpha(parts[i])) || (parts[i].len() == 3 && is_digit(parts[i])))
    {
        i += 1;
    }

    let mut seen_variants: Vec<String> = Vec::new();
    while i < parts.len() {
        let p = parts[i];
        let is_variant = ((5..=8).contains(&p.len()) && is_alnum(p))
            || (p.len() == 4 && p.as_bytes()[0].is_ascii_digit() && is_alnum(p));
        if !is_variant {
            break;
        }
        let lower = p.to_ascii_lowercase();
        if seen_variants.contains(&lower) {
            return false;
        }
        seen_variants.push(lower);
        i += 1;
    }

    let mut seen_singletons: Vec<u8> = Vec::new();
    while i < parts.len() && parts[i].len() == 1 {
        let singleton = parts[i].as_bytes()[0].to_ascii_lowercase();
        if singleton == b'x' {
            break;
        }
        if !singleton.is_ascii_alphanumeric() || seen_singletons.contains(&singleton) {
            return false;
        }
        seen_singletons.push(singleton);
        i += 1;
        let mut ext_count = 0;
        while i < parts.len() && (2..=8).contains(&parts[i].len()) && is_alnum(parts[i]) {
            i += 1;
            ext_count += 1;
        }
        if ext_count == 0 {
            return false;
        }
    }

    if i < parts.len() && parts[i].eq_ignore_ascii_case("x") {
        i += 1;
        let mut priv_count = 0;
        while i < parts.len() && (1..=8).contains(&parts[i].len()) && is_alnum(parts[i]) {
            i += 1;
            priv_count += 1;
        }
        if priv_count == 0 {
            return false;
        }
    }

    i == parts.len()
}

fn valid_authority(authority: &str) -> bool {
    let host_port = match authority.split_once('@') {
        Some((userinfo, host_port)) if !userinfo.contains(['[', ']']) => host_port,
        Some(_) => return false,
        None => authority,
    };

    if let Some(ipv6) = host_port.strip_prefix('[') {
        return ipv6.split_once(']').is_some_and(|(address, port)| {
            address.parse::<Ipv6Addr>().is_ok()
                && (port.is_empty() || port.strip_prefix(':').is_some_and(valid_port))
        });
    }

    let (host, port) = match host_port.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (host_port, None),
    };
    domain_name(host, true) && port.is_none_or(valid_port)
}

fn valid_port(port: &str) -> bool {
    port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

fn validate_author(author: &FeedAuthor) -> Result<(), FeedError> {
    required("author.name", &author.name)?;
    if let Some(value) = &author.url {
        url("author.url", value)?;
    }
    if author.email.as_deref().is_some_and(|email| !valid_email(email)) {
        return Err(FeedError::InvalidEmail);
    }
    Ok(())
}

fn valid_email(email: &str) -> bool {
    email.split_once('@').is_some_and(|(local, domain)| {
        local.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_{}|~".contains(&byte) || byte == b'\x60'
                })
        }) && domain_name(domain, false)
    })
}

fn domain_name(host: &str, allow_iri: bool) -> bool {
    let host = if allow_iri {
        host.strip_suffix('.').unwrap_or(host)
    } else {
        host
    };
    host.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|character| {
                character.is_ascii_alphanumeric()
                    || character == '-'
                    || (allow_iri
                        && (character == '_' || (!character.is_ascii() && character.is_alphanumeric())))
            })
    })
}

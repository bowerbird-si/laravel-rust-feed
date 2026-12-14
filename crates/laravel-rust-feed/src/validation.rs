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

pub(crate) fn url(field: &'static str, value: &str) -> Result<(), FeedError> {
    let (scheme, rest) = value.split_once("://").ok_or(FeedError::InvalidUrl(field))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if http_scheme(scheme) && iri_characters(value) && valid_authority(authority) {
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

    if scheme.starts_with(|character: char| character.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
        && !scheme.eq_ignore_ascii_case("javascript")
        && !scheme.eq_ignore_ascii_case("data")
        && !rest.is_empty()
        && iri_characters(rest)
    {
        Ok(())
    } else {
        Err(FeedError::InvalidAtomId(field))
    }
}

fn http_scheme(scheme: &str) -> bool {
    scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
}

fn iri_characters(value: &str) -> bool {
    value.chars().all(|character| {
        xml_character(character)
            && !character.is_whitespace()
            && !character.is_control()
            && !matches!(character, '<' | '>' | '"' | '\\' | '^' | '{' | '}' | '|')
    }) && value.match_indices('%').all(|(index, _)| {
        value
            .as_bytes()
            .get(index + 1..index + 3)
            .is_some_and(|escape| escape.iter().all(u8::is_ascii_hexdigit))
    })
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

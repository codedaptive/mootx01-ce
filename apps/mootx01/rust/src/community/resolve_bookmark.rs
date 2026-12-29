//! `resolve_bookmark`: the location a community bookmark names.

use std::path::PathBuf;

/// The path of the file URL that the bookmark bytes hold as UTF-8 text, or
/// `None` when they name no file URL. This is the second form of Swift's
/// `CommunityBookmarkResolution.resolve`; Rust has no bookmark API, so the
/// first form (a real bookmark) does not exist here (S-530).
///
/// The text must hold only RFC 3986 characters, every `%` followed by two
/// hex digits; a space or a non-ASCII byte is refused, not percent-encoded.
/// The scheme is `file` in any case, then either `//`, an authority that is
/// dropped, and an absolute path, or a bare absolute path. The query and
/// fragment are not part of the path. The path is percent-decoded and must
/// be UTF-8; a trailing `/` is dropped.
pub(crate) fn resolve_bookmark(bytes: &[u8]) -> Option<PathBuf> {
    let text = std::str::from_utf8(bytes).ok()?;
    if !is_url_text(text) {
        return None;
    }
    let (scheme, rest) = text.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("file") {
        return None;
    }
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let encoded = match rest.strip_prefix("//") {
        Some(authority_and_path) => &authority_and_path[authority_and_path.find('/')?..],
        None if rest.starts_with('/') => rest,
        None => return None,
    };
    let decoded = percent_decode(encoded)?;
    let path = match decoded.strip_suffix('/') {
        Some(trimmed) if !trimmed.is_empty() => trimmed,
        _ => decoded.as_str(),
    };
    Some(platform_path(path))
}

/// Every byte is an RFC 3986 character and every `%` starts a valid escape.
fn is_url_text(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.iter().enumerate().all(|(index, &byte)| match byte {
        b'%' => bytes.get(index + 1..index + 3).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)),
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => true,
        _ => b"-._~:/?#[]@!$&'()*+,;=".contains(&byte),
    })
}

/// `None` when the decoded bytes are not UTF-8. Escapes are already valid.
fn percent_decode(encoded: &str) -> Option<String> {
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = std::str::from_utf8(bytes.get(index + 1..index + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// On Windows a file URL path `/C:/...` is the drive path `C:/...` (S-530).
#[cfg(windows)]
fn platform_path(path: &str) -> PathBuf {
    let bytes = path.as_bytes();
    let is_drive = bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':';
    PathBuf::from(if is_drive { &path[1..] } else { path })
}

#[cfg(not(windows))]
fn platform_path(path: &str) -> PathBuf {
    PathBuf::from(path)
}

#[cfg(test)] #[path = "resolve_bookmark_tests.rs"] mod tests;

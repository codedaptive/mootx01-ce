//! A typed absolute path as a `file:` URL (S-530 items 1 and 3; RFC 8089 §2 and appendix E).
//!
//! Every UTF-8 byte but the RFC 3986 unreserved set and the `/` separators is percent-encoded
//! in uppercase hex. A Windows drive keeps its colon literal (`file:///C:/…`, RFC 8089 E.2);
//! a UNC path puts its host in the authority (`file://host/share/…`, RFC 8089 E.3.1).
//! The Swift daemon reads this URL back from the bookmark bytes
//! (CommunityBookmarkResolution.swift), so both ports' daemons see the same form.

use super::bookmark_path_error::BookmarkPathError;
use super::path_style::PathStyle;

/// The `file:` URL for `path`, read in `style`.
pub fn file_url_for_path(path: &str, style: PathStyle) -> Result<String, BookmarkPathError> {
    match style {
        PathStyle::Posix if path.starts_with('/') => Ok(format!("file://{}", encode(path))),
        PathStyle::Posix => Err(BookmarkPathError::NotAbsolute),
        PathStyle::Windows => windows_url(&path.replace('\\', "/")),
    }
}

/// `path` has its `\` separators already turned into `/`.
fn windows_url(path: &str) -> Result<String, BookmarkPathError> {
    if let Some(unc) = path.strip_prefix("//") {
        return unc_url(unc);
    }
    match path.as_bytes() {
        [drive, b':', b'/', ..] if drive.is_ascii_alphabetic() => {
            Ok(format!("file:///{}:{}", char::from(*drive), encode(&path[2..])))
        }
        _ => Err(BookmarkPathError::NotAbsolute),
    }
}

/// `unc` is a UNC path after its leading `//`: `host/share[/rest]`.
fn unc_url(unc: &str) -> Result<String, BookmarkPathError> {
    if unc.starts_with("?/") || unc.starts_with("./") {
        return Err(BookmarkPathError::UnsupportedForm);
    }
    let mut parts = unc.splitn(3, '/');
    let host = parts.next().unwrap_or_default();
    let share = parts.next().unwrap_or_default();
    if host.is_empty() || share.is_empty() {
        return Err(BookmarkPathError::NotAbsolute);
    }
    Ok(format!("file://{}", encode(unc)))
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

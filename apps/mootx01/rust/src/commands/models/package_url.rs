//! commands/models/package_url.rs — package URLs and the local path a `file://` URL names (shared by
//! the manifest parser, the manifest load and the fetch).

use std::path::PathBuf;

/// A package URL: `https://<host>/...`, or a `file://`
/// URL that `file_url_path` reads (no host or `localhost`, no query or
/// fragment, complete `%XX` escapes). The scheme is lower case.
pub(super) fn is_package_url(url: &str) -> bool {
    if let Some(rest) = url.strip_prefix("https://") {
        return rest.split(&['/', '?', '#'][..]).next().is_some_and(|host| !host.is_empty());
    }
    url.starts_with("file://") && file_url_path(url).is_ok()
}

/// The local path a `file://` URL names, `%XX` escapes decoded. Only an empty
/// or `localhost` host is accepted, and a query, a fragment or an incomplete
/// escape is refused, so the path is the one Swift's `URL.path` gives.
pub(super) fn file_url_path(url: &str) -> Result<PathBuf, String> {
    let rest = url.strip_prefix("file://").ok_or("not a file URL")?;
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    if !path.starts_with('/') || path.contains(&['?', '#'][..]) { return Err(format!("{url} is not a local file URL")); }
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok())
                .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|h| u8::from_str_radix(h, 16).ok())
                .ok_or_else(|| format!("{url} has an invalid escape"))?;
            decoded.push(hex);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).map(PathBuf::from).map_err(|_| format!("{url} does not decode to UTF-8"))
}

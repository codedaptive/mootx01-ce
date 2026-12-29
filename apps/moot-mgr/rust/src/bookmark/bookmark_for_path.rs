//! A typed absolute path as a community-1.1 bookmark (S-530 items 1 and 3): standard padded
//! base64 of its `file:` URL's UTF-8 bytes (RFC 8089; community-1.1 rule 2).

use base64::{engine::general_purpose::STANDARD, Engine};

use super::bookmark_path_error::BookmarkPathError;
use super::file_url_for_path::file_url_for_path;
use super::path_style::PathStyle;

/// The bookmark argument for `path`, read in `style`.
pub fn bookmark_for_path(path: &str, style: PathStyle) -> Result<String, BookmarkPathError> {
    file_url_for_path(path, style).map(|url| STANDARD.encode(url))
}

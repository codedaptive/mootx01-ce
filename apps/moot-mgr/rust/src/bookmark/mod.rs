//! A typed path to a community-1.1 bookmark (S-530): the absolute path as a percent-encoded
//! UTF-8 `file:` URL (RFC 8089), base64-encoded for the wire.
//!
//! Nothing calls these yet: no Rust route sends a bookmark. The caller to come is the Rust
//! server's Obsidian and transfer routes (MOOT_MGR_SPEC §17.5, S-530 item 3), which turn the
//! path the user types into a bookmark, and refuse a path that is not absolute, before any
//! daemon call.

mod bookmark_for_path;
mod bookmark_path_error;
mod file_url_for_path;
mod path_style;

pub use bookmark_for_path::bookmark_for_path;
pub use bookmark_path_error::BookmarkPathError;
pub use file_url_for_path::file_url_for_path;
pub use path_style::PathStyle;

#[cfg(test)]
#[path = "path_style_tests.rs"]
mod path_style_tests;
#[cfg(test)]
#[path = "file_url_for_path_tests.rs"]
mod file_url_for_path_tests;
#[cfg(test)]
#[path = "bookmark_for_path_tests.rs"]
mod bookmark_for_path_tests;

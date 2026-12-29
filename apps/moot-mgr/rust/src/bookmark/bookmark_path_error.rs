//! Why a typed path has no bookmark (S-530 item 3: the page refuses a path that is not
//! absolute before any daemon call; RFC 8089 has no form for the others).

use std::fmt;

/// A typed path that cannot become a `file:` URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkPathError {
    /// Empty, relative, drive-relative, rooted without a drive, or UNC with no host or share.
    NotAbsolute,
    /// A Windows verbatim (`\\?\`) or device (`\\.\`) path, which RFC 8089 cannot express.
    UnsupportedForm,
}

impl fmt::Display for BookmarkPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAbsolute => "the path is not absolute",
            Self::UnsupportedForm => "this path form has no file URL",
        })
    }
}

impl std::error::Error for BookmarkPathError {}

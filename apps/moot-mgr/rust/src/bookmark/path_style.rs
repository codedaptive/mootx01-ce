//! Which path syntax a typed path is read in (S-530 item 3; RFC 8089 appendix E.2 for the
//! Windows forms).

/// The path syntax `file_url_for_path` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathStyle {
    /// `/`-separated, absolute when it starts with `/`.
    Posix,
    /// A drive path (`C:\…`) or a UNC path (`\\host\share\…`); `/` and `\` both separate.
    Windows,
}

impl PathStyle {
    /// The style of the platform this binary was built for.
    pub fn host() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Posix
        }
    }
}

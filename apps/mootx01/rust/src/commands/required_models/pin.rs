//! commands/required_models/pin.rs — one pin of a package.

/// One pin of a package: a regular file and its sha256, or a directory and
/// its mootx01-directory-sha256-v1 digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub path: String,
    pub sha256: String,
    pub is_directory: bool,
}

//! `ScannerMatch`: one scanner match with code-point offsets and groups.

/// One scanner match, with code-point offsets and all capturing groups.
///
/// `groups[0]` is always the full match text.  `groups[1..]` are
/// capturing groups in order; `None` for non-participating groups
/// (matches Python's `match.group(N)` returning `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannerMatch {
    /// Code-point index of the first character of the match (inclusive).
    pub start_cp: usize,
    /// Code-point index just past the last character of the match (exclusive).
    pub end_cp: usize,
    /// `groups[0]` = full match; `groups[1..]` = numbered capturing groups.
    pub groups: Vec<Option<String>>,
}

//! `grapheme_prefix`: the leading slice of a string holding its first n
//! extended grapheme clusters. Twin of Swift's `String.prefix(n)`, which counts
//! Characters, so both ports cut previews and subjects at the same boundary.

use unicode_segmentation::UnicodeSegmentation;

/// The first `n` extended grapheme clusters of `s`; all of `s` when it has `n`
/// or fewer.
pub(crate) fn grapheme_prefix(s: &str, n: usize) -> &str {
    match s.grapheme_indices(true).nth(n) {
        Some((end, _)) => &s[..end],
        None => s,
    }
}

#[cfg(test)]
#[path = "grapheme_prefix_tests.rs"]
mod tests;

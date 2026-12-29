//! `drawer_subject`: a drawer's display subject, or its content's first 60
//! grapheme clusters.

use crate::grapheme_prefix::grapheme_prefix;

use super::{trim_swift_whitespaces, DrawerInput};

/// Extract a display subject from a DrawerInput.
///
/// Uses subject field if non-empty; falls back to content prefix (60 grapheme
/// clusters, trimmed).
///   1. Take the first 60 extended grapheme clusters, as Swift's `prefix(60)`
///      does, so ZWJ sequences and combining marks are never split.
///   2. Then trim Swift whitespace (is_swift_whitespace; NOT newlines).
///
/// The order matters: take the 60 clusters first, then trim.
pub(super) fn drawer_subject(drawer: &DrawerInput) -> String {
    if let Some(ref sub) = drawer.subject {
        if !sub.is_empty() {
            return sub.clone();
        }
    }
    // Fallback: take the first 60 grapheme clusters, then trim Swift
    // .whitespaces (is_swift_whitespace; NOT newlines or \r).
    let preview = trim_swift_whitespaces(grapheme_prefix(&drawer.content, 60));
    if preview.is_empty() {
        drawer.id.clone()
    } else {
        preview.to_string()
    }
}

#[cfg(test)]
#[path = "drawer_subject_tests.rs"]
mod tests;

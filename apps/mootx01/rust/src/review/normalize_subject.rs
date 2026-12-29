//! `normalize_subject`: the duplicate-detection key of a subject.

// unicode-normalization: NFC normalization for normalize_subject.
use unicode_normalization::UnicodeNormalization;

use super::is_swift_whitespace::is_swift_whitespace;

/// Normalize a subject string for duplicate-detection comparison.
///
/// Applies: NFC + lowercase + whitespace-collapse using is_swift_whitespace.
///
///   1. NFC normalization.
///      A decomposed subject ("e" + U+0301) must normalize to the same key as the
///      precomposed form ("é"). The `unicode-normalization` crate provides `.nfc()`.
///   2. Split on is_swift_whitespace, not `split_whitespace`: newlines are not
///      separators, so "hello\nworld" stays one token.
pub(super) fn normalize_subject(subject: &str) -> String {
    // Step 1: NFC normalize.
    let nfc: String = subject.nfc().collect();
    // Step 2: lowercase + split on Swift .whitespaces (NOT newlines) + filter empty + rejoin.
    nfc.to_lowercase()
        .split(is_swift_whitespace)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[path = "normalize_subject_tests.rs"]
mod tests;

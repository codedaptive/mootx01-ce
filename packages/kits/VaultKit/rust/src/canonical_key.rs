//! `canonical_key`: the form under which two export-manifest keys are one key.
//! Swift's `String` compares manifest keys under Unicode canonical
//! equivalence; NFC gives Rust the same equality (R-372).

use std::borrow::Cow;
use unicode_normalization::{is_nfc, UnicodeNormalization};

/// `key` in Unicode NFC, borrowed when it already is. Two keys are
/// canonically equivalent exactly when their canonical keys are equal. Used
/// only to compare: a manifest stores each key's original bytes.
pub(crate) fn canonical_key(key: &str) -> Cow<'_, str> {
    if is_nfc(key) {
        Cow::Borrowed(key)
    } else {
        Cow::Owned(key.nfc().collect())
    }
}

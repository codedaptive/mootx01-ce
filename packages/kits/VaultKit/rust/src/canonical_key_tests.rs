// codechi:test zut
use crate::canonical_key::canonical_key;
use std::borrow::Cow;

#[test]
fn nfc_key_is_borrowed_unchanged() {
    let key = canonical_key("caf\u{e9}");
    assert!(matches!(key, Cow::Borrowed(_)));
    assert_eq!(key, "caf\u{e9}");
}

#[test]
fn decomposed_key_is_owned_and_composed() {
    let key = canonical_key("cafe\u{0301}");
    assert!(matches!(key, Cow::Owned(_)));
    assert_eq!(key, "caf\u{e9}");
}

#[test]
fn kelvin_sign_normalizes_to_k() {
    assert_eq!(canonical_key("\u{212a}"), "K");
}

#[test]
fn greek_question_mark_normalizes_to_semicolon() {
    assert_eq!(canonical_key("\u{037e}"), ";");
}

#[test]
fn greek_varia_normalizes_to_grave_accent() {
    assert_eq!(canonical_key("\u{1fef}"), "`");
}

#[test]
fn ascii_key_is_borrowed_unchanged() {
    let key = canonical_key("plain.md");
    assert!(matches!(key, Cow::Borrowed(_)));
    assert_eq!(key, "plain.md");
}

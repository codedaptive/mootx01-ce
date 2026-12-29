// codechi:test zut
use super::normalize_subject;

/// normalize_subject collapses whitespace and lowercases correctly.
#[test]
fn b2_u7_normalize_subject() {
    assert_eq!(normalize_subject("Research  Notes"), "research notes");
    assert_eq!(normalize_subject("  Hello   World  "), "hello world");
    assert_eq!(normalize_subject(""), "");
}

/// normalize_subject applies NFC before comparison.
///
/// NFD "écafe" and NFC "\u{e9}cafe" must produce the same normalized key.
/// Without NFC, these would be different strings — breaking duplicate detection
/// for drawers with decomposed Unicode subjects.
#[test]
fn f9_u1_normalize_subject_nfc() {
    // NFD: "e" + combining acute (U+0301) + "cafe"
    let nfd = "e\u{0301}cafe";
    // NFC: precomposed é (U+00E9) + "cafe"
    let nfc = "\u{00e9}cafe";
    // After NFC normalization, both should produce the same lowercase key.
    let key_nfd = normalize_subject(nfd);
    let key_nfc = normalize_subject(nfc);
    assert_eq!(
        key_nfd, key_nfc,
        "NFD and NFC forms of the same subject must normalize to the same key; \
         got '{}' vs '{}'", key_nfd, key_nfc
    );
    assert_eq!(key_nfd, "\u{00e9}cafe", "normalized key should be NFC lowercase");
}

/// normalize_subject does NOT split on newlines.
///
/// normalize_subject splits on Swift whitespace, which excludes newlines.
/// "hello\nworld" must stay one token; split_whitespace would break it up.
#[test]
fn f9_u2_normalize_subject_no_newline_split() {
    // Subject with embedded newline: newlines are not separators here.
    let key = normalize_subject("hello\nworld");
    // Must stay as one token containing the newline, not be split into two tokens.
    assert_eq!(
        key, "hello\nworld",
        "normalize_subject must NOT split on newlines (Swift .whitespaces excludes \\n); \
         got '{:?}'", key
    );
}

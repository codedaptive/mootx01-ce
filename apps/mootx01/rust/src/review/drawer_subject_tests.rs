// codechi:test rit
use super::drawer_subject;
use crate::review::DrawerInput;

/// drawer_subject takes 60 grapheme clusters (not 60 bytes) from content.
///
/// For content consisting of 65 CJK characters (3 bytes each), a byte-indexed
/// &content[..60] would only capture 20 characters (byte 60 ends the 20th).
/// The cut takes the first 60 grapheme clusters instead.
#[test]
fn f9_u3_drawer_subject_cjk_60_chars_not_bytes() {
    // 65 CJK characters (U+7684 "的"), each 3 bytes in UTF-8.
    let cjk_content: String = std::iter::repeat('\u{7684}').take(65).collect();
    assert_eq!(cjk_content.len(), 195, "sanity: 65 × 3 bytes = 195");

    let drawer = DrawerInput {
        id: "test-id".to_string(),
        subject: None,
        content: cjk_content,
        filed_at: String::new(),
        tombstoned_at: None,
        added_by: None,
    };

    // drawer_subject should return the first 60 CHARACTERS, not 60 bytes.
    let subject = drawer_subject(&drawer);
    let expected: String = std::iter::repeat('\u{7684}').take(60).collect();
    assert_eq!(
        subject, expected,
        "drawer_subject must take first 60 chars (not 60 bytes) from CJK content"
    );
    // The subject must be exactly 60 CJK chars (180 bytes), not 20 CJK chars (60 bytes).
    assert_eq!(subject.chars().count(), 60, "expected 60 chars");
    assert_eq!(subject.len(), 180, "expected 180 bytes (60 × 3)");
}

/// drawer_subject trims AFTER taking the prefix.
///
/// The trim happens after the prefix, not before. If a 60-char prefix ends
/// with trailing spaces, those are trimmed. Trimming first and then slicing
/// would give a different (longer) result for content that starts with spaces.
#[test]
fn f9_u4_drawer_subject_trim_after_prefix() {
    // Content: 4 leading spaces + 60 chars of 'x' = 64 chars total.
    // prefix(60) = "    " + "x"×56. After trim = "x"×56.
    // Trimming before slicing would yield "x"×60 instead.
    let content = format!("    {}", "x".repeat(60)); // 64 chars total
    let drawer = DrawerInput {
        id: "test-id".to_string(),
        subject: None,
        content,
        filed_at: String::new(),
        tombstoned_at: None,
        added_by: None,
    };

    // Order: prefix(60) → "    " + "x"×56 → trim → "x"×56
    let subject = drawer_subject(&drawer);
    assert_eq!(
        subject, "x".repeat(56),
        "drawer_subject must apply trim AFTER prefix, not before; \
         leading spaces in the prefix must be trimmed from the result"
    );
}

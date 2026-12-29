// codechi:test rit
use super::generate_session;
use crate::review::review_test_support::assert_vector_parity;
use crate::review::{DrawerInput, ReviewKind};

// -----------------------------------------------------------------------
// Parity tests — one per vector file
// -----------------------------------------------------------------------

/// Morning session with a single active drawer.
/// Covers: section generation, item, action, no duplicate groups.
#[test]
fn b2_p1_morning_single_drawer_parity() {
    assert_vector_parity("morning-single-drawer.json");
}

/// Morning session with two drawers sharing the same subject.
/// Covers: duplicate-group detection (same normalized subject), two actions.
#[test]
fn b2_p2_morning_duplicate_group_parity() {
    assert_vector_parity("morning-duplicate-group.json");
}

/// End-of-day session with a single active drawer.
/// Covers: endOfDay section title "Today's items".
#[test]
fn b2_p3_endofday_single_drawer_parity() {
    assert_vector_parity("endofday-single-drawer.json");
}

/// Weekly session with a single active drawer.
/// Covers: weekly section title "This week's items".
#[test]
fn b2_p4_weekly_single_drawer_parity() {
    assert_vector_parity("weekly-single-drawer.json");
}

/// Morning session with an empty estate (no active drawers).
/// Covers: empty-estate fingerprint (SHA-256 of empty string), empty arrays,
///         and the specific session UUID that results from empty-estate inputs.
#[test]
fn b2_p5_empty_estate_parity() {
    assert_vector_parity("empty-estate.json");
}

/// Tombstoned drawers are excluded from the session.
#[test]
fn b2_u4_tombstoned_drawers_excluded() {
    let active = DrawerInput {
        id: "d1000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Active".to_string()),
        content: "Active drawer.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: None,
        added_by: None,
    };
    let dead = DrawerInput {
        id: "d2000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Dead".to_string()),
        content: "Tombstoned drawer.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: Some("2026-08-23T09:00:00.000Z".to_string()),
        added_by: None,
    };
    let session = generate_session(
        ReviewKind::Morning,
        &[active, dead],
        "2026-08-23T10:00:00.000Z",
    );
    // Only one item in the section (the dead drawer is excluded).
    let sections = session["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 1);
    let items = sections[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "tombstoned drawer must not appear in items");
    // Only one action.
    let actions = session["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 1, "tombstoned drawer must not appear in actions");
}

/// System-origin drawers (added_by prefixed "system:") are implementation
/// artifacts and never appear in a review session, its items or its actions.
#[test]
fn system_origin_drawers_excluded_from_review_session() {
    let normal = DrawerInput {
        id: "d3000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Normal".to_string()),
        content: "Normal drawer.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: None,
        added_by: Some("user:bob".to_string()),
    };
    let system = DrawerInput {
        id: "d4000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Capture sentinel".to_string()),
        content: "System drawer.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: None,
        added_by: Some("system:personal/capture".to_string()),
    };
    let session = generate_session(
        ReviewKind::Morning,
        &[normal, system],
        "2026-08-23T10:00:00.000Z",
    );
    // Only the user drawer survives into the section and the actions.
    let sections = session["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 1);
    let items = sections[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "system-origin drawer must not appear in items");
    assert_eq!(items[0]["detail"].as_str(), Some("Normal drawer."));
    let actions = session["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 1, "system-origin drawer must not appear in actions");
}

/// Equivalent inputs produce byte-identical sessions (determinism contract).
#[test]
fn b2_u5_determinism_same_input_same_output() {
    let d = DrawerInput {
        id: "d1000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Test".to_string()),
        content: "Test content.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: None,
        added_by: None,
    };
    let drawers = vec![d];
    let s1 = generate_session(ReviewKind::Morning, &drawers, "2026-08-23T09:00:00.000Z");
    let s2 = generate_session(ReviewKind::Morning, &drawers, "2026-08-23T09:00:00.000Z");
    let j1 = serde_json::to_string(&s1).unwrap();
    let j2 = serde_json::to_string(&s2).unwrap();
    assert_eq!(j1, j2, "same inputs must produce byte-identical sessions");
}

/// Different `now` produces a different session ID.
///
/// The session ID incorporates `now`, so a different timestamp → different ID.
#[test]
fn b2_u6_different_now_different_session_id() {
    let d = DrawerInput {
        id: "d1000000-0000-0000-0000-000000000001".to_string(),
        subject: Some("Test".to_string()),
        content: "Test content.".to_string(),
        filed_at: "2026-08-23T08:00:00.000Z".to_string(),
        tombstoned_at: None,
        added_by: None,
    };
    let drawers = vec![d];
    let s1 = generate_session(ReviewKind::Morning, &drawers, "2026-08-23T09:00:00.000Z");
    let s2 = generate_session(ReviewKind::Morning, &drawers, "2026-08-23T10:00:00.000Z");
    assert_ne!(
        s1["id"].as_str().unwrap(),
        s2["id"].as_str().unwrap(),
        "different now must produce different session IDs",
    );
}

/// Section is absent when the estate is empty.
#[test]
fn b2_u8_empty_estate_no_sections() {
    let session = generate_session(ReviewKind::Morning, &[], "2026-08-23T09:00:00.000Z");
    let sections = session["sections"].as_array().unwrap();
    assert!(sections.is_empty(), "empty estate must produce no sections");
    let actions = session["actions"].as_array().unwrap();
    assert!(actions.is_empty(), "empty estate must produce no actions");
}

// -----------------------------------------------------------------------
// Parity tests — non-ASCII canonical vectors
// -----------------------------------------------------------------------

/// Decomposed Unicode subject parity.
///
/// Two drawers with NFD ("écafe") and NFC ("écafe") subject forms.
/// After NFC normalization, both produce the same duplicate-detection key
/// and must be grouped as duplicates.
#[test]
fn f9_p1_decomposed_unicode_subject_parity() {
    assert_vector_parity("non-ascii-decomposed-unicode-subject.json");
}

/// CJK content 60-character boundary parity.
///
/// One drawer with 65 CJK characters (U+7684 × 65), no subject.
/// drawer_subject falls back to content prefix(60 grapheme clusters). A
/// byte-indexed slice would take only 20 characters here: U+7684 is 3 bytes.
/// The cut counts grapheme clusters, not bytes.
#[test]
fn f9_p2_cjk_content_60_boundary_parity() {
    assert_vector_parity("non-ascii-cjk-content-60-boundary.json");
}

/// Newline-bearing subject parity.
///
/// Two drawers with subject "hello\nworld" (literal embedded newline).
/// Newlines are not separators for normalize_subject, so the subject stays one
/// token and both drawers form a duplicate group.
///
/// Taking split_whitespace instead would split on the newline and break that grouping.
#[test]
fn f9_p3_newline_bearing_subject_parity() {
    assert_vector_parity("non-ascii-newline-subject.json");
}

/// Multi-scalar grapheme clusters stay intact in content previews.
#[test]
fn f9_p4_grapheme_cluster_cut_parity() {
    assert_vector_parity("non-ascii-grapheme-cluster-cut.json");
}

/// detail uses prefix(120 grapheme clusters), not prefix(120 bytes).
///
/// For 125 CJK characters (3 bytes each = 375 bytes), a byte-indexed
/// &detail[..120] would take only 40 chars. The grapheme cut takes 120.
#[test]
fn f9_u5_detail_cjk_120_chars_not_bytes() {
    // 125 CJK characters, each 3 bytes in UTF-8.
    let cjk_content: String = std::iter::repeat('\u{7684}').take(125).collect();
    assert_eq!(cjk_content.len(), 375, "sanity: 125 × 3 bytes = 375");

    let drawer = DrawerInput {
        id: "detail-test-id".to_string(),
        subject: Some("explicit subject".to_string()), // non-empty so subject != detail
        content: cjk_content,
        filed_at: String::new(),
        tombstoned_at: None,
        added_by: None,
    };

    // Generate a session with this one drawer. The detail field in the
    // generated session item must be prefix(120 grapheme clusters), not prefix(120 bytes).
    let now = "2026-08-24T09:00:00.000Z";
    let session = generate_session(ReviewKind::Morning, &[drawer], now);
    let sections = session["sections"].as_array().unwrap();
    assert!(!sections.is_empty(), "session must have a section");
    let items = sections[0]["items"].as_array().unwrap();
    assert!(!items.is_empty(), "section must have an item");
    let detail = items[0]["detail"].as_str().unwrap();
    let expected: String = std::iter::repeat('\u{7684}').take(120).collect();
    assert_eq!(
        detail, expected,
        "detail must be first 120 CHARS (not 40 chars from 120 bytes) for CJK content"
    );
    assert_eq!(detail.chars().count(), 120, "expected 120 chars in detail");
}

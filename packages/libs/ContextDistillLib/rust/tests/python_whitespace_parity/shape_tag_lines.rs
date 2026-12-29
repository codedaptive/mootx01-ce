// codechi:test zit
//! Shape classifier tag-line parsing with a U+001F lead.

use super::support::{expected_four_turn_dialogue, four_turn_transcript};

use context_distill_lib::shape::classify_record;

/// A transcript whose lines begin with U+001F must classify as dialogue
/// with four tag lines, exactly as the oracle does.
///
/// Python's `\s` covers U+001F, so the oracle reads `\x1fUser:` as a speaker
/// label. The Rust tag-line parser in `shape` must do the same.
#[test]
fn r19_classify_record_1f_separator_is_dialogue() {
    let decision = classify_record(&four_turn_transcript("\u{1f}"));
    assert_eq!(decision.primary, "dialogue");
    assert_eq!(decision.features.get("tag_lines"), Some(&4));
    assert_eq!(decision, expected_four_turn_dialogue());
}

/// Control: the same transcript with ASCII-space leads matches the oracle.
///
/// The oracle returns the same decision as the U+001F variant.
#[test]
fn r19_classify_record_ascii_space_lead_control() {
    let decision = classify_record(&four_turn_transcript(" "));
    assert_eq!(decision.primary, "dialogue");
    assert_eq!(decision.features.get("tag_lines"), Some(&4));
    assert_eq!(decision, expected_four_turn_dialogue());
}

/// Control: the same transcript with NBSP (U+00A0) leads matches the oracle.
///
/// Rust's `char::is_whitespace` and Python's `\s` both accept U+00A0, so this
/// vector fixes the shared expectation.
#[test]
fn r19_classify_record_nbsp_lead_control() {
    let decision = classify_record(&four_turn_transcript("\u{a0}"));
    assert_eq!(decision.primary, "dialogue");
    assert_eq!(decision.features.get("tag_lines"), Some(&4));
    assert_eq!(decision, expected_four_turn_dialogue());
}

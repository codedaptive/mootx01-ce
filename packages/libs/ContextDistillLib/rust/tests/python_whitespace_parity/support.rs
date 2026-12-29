//! The Python isspace set, and the four-turn transcript with its oracle shape decision.

use context_distill_lib::shape::ShapeDecision;
use std::collections::HashMap;

/// The 29 code points for which `str.isspace()` is true in CPython 3.14.6 and 3.15.0.
///
/// Printed by `python3 -I` over every code point in `0..0x110000`:
/// 09-0D, 1C-1F, 20, 85, A0, 1680, 2000-200A, 2028, 2029, 202F, 205F, 3000.
pub(super) const PYTHON_ISSPACE: [u32; 29] = [
    0x09, 0x0A, 0x0B, 0x0C, 0x0D,
    0x1C, 0x1D, 0x1E, 0x1F,
    0x20, 0x85, 0xA0, 0x1680,
    0x2000, 0x2001, 0x2002, 0x2003, 0x2004, 0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200A,
    0x2028, 0x2029, 0x202F, 0x205F, 0x3000,
];

/// Four alternating speaker turns, each line prefixed with `lead`.
pub(super) fn four_turn_transcript(lead: &str) -> String {
    format!(
        "{lead}User: hello\n{lead}Assistant: hi\n{lead}User: thanks\n{lead}Assistant: ok"
    )
}

/// The oracle's `classify_record` output for the four-turn transcript with an
/// ASCII-space, NBSP or U+001F lead. All three variants have 56 code points,
/// so one expected value serves all of them.
///
/// Built from `record_shape_classifier.classify_record(...).as_dict()`.
pub(super) fn expected_four_turn_dialogue() -> ShapeDecision {
    let scores_raw: [(&str, i32); 5] = [
        ("dialogue", 17),
        ("timeline", 0),
        ("outline", 0),
        ("entity_dense", 0),
        ("prose", 4),
    ];
    let features_raw: [(&str, i64); 19] = [
        ("chars", 56),
        ("lines", 4),
        ("tag_lines", 4),
        ("distinct_tags", 2),
        ("known_speaker_lines", 4),
        ("tag_line_pct", 100),
        ("top2_tag_pct", 100),
        ("tag_switch_pct", 100),
        ("date_lead_lines", 0),
        ("date_lead_pct", 0),
        ("bullet_lines", 0),
        ("bullet_line_pct", 0),
        ("heading_lines", 0),
        ("pipe_parts", 1),
        ("pipe_date_parts", 0),
        ("date_mentions", 0),
        ("number_mentions", 0),
        ("email_mentions", 0),
        ("average_line_chars", 14),
    ];
    ShapeDecision {
        primary: "dialogue".to_string(),
        labels: vec!["dialogue".to_string()],
        scores: scores_raw.iter().map(|(k, v)| (k.to_string(), *v)).collect::<HashMap<_, _>>(),
        features: features_raw.iter().map(|(k, v)| (k.to_string(), *v)).collect::<HashMap<_, _>>(),
        confidence_margin: 13,
    }
}

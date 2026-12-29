// codechi:test zit
//! Exact rendering of a non-whitespace gap inside one peer turn.

use context_distill_lib::atoms::IntentAtom;
use context_distill_lib::selection::render_exact;
use std::collections::HashSet;

#[test]
fn peer_nonwhitespace_gap_within_one_turn_renders_as_one_space() {
    let source = "Alice: Keep one. omit me Keep two.";
    let source_chars: Vec<char> = source.chars().collect();
    let atoms = vec![
        IntentAtom {
            atom_id: 0,
            start: 0,
            end: 7,
            text: "Alice: ".into(),
            kind: "peer-speaker-prefix".into(),
            speaker: Some("alice".into()),
            dependencies: vec![],
            hard_required: false,
        },
        IntentAtom {
            atom_id: 1,
            start: 7,
            end: 16,
            text: "Keep one.".into(),
            kind: "peer-sentence-or-entry".into(),
            speaker: Some("alice".into()),
            dependencies: vec![0],
            hard_required: false,
        },
        IntentAtom {
            atom_id: 2,
            start: 25,
            end: 34,
            text: "Keep two.".into(),
            kind: "peer-sentence-or-entry".into(),
            speaker: Some("alice".into()),
            dependencies: vec![0],
            hard_required: false,
        },
    ];
    let selected = HashSet::from([0, 1, 2]);
    let (rendered, _) = render_exact(&source_chars, &atoms, &selected, &HashSet::new());
    assert_eq!(rendered, "Alice: Keep one. Keep two.");
}

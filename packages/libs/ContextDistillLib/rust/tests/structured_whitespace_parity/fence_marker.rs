// codechi:test zut
//! The fence marker under indentation, for speaker_turns and structured_atoms.

use super::support::{atom_texts, span_labels, structured, turn_labels, turns_of};

// ---------------------------------------------------------------------------
// Fence marker under indentation (speaker_turns and structured_atoms)
//
// The fence marker is the first character of the fence token (group 1 of
// FENCE_OPEN_RE), not the first character of the opening line. Leading whitespace
// is not the fence character, so an indented opener keeps its own marker, and the
// closer with that marker ends the fence at any indentation. Each entry point has
// four cases: an indented backtick opener with a closer at another indentation, a
// tab-indented tilde opener with a differently indented closer, an indented
// mismatched marker that must not close the fence, and an unindented control. Every
// case has content after the fence.
//
// Reproduce a case from packages/libs/ContextDistillLib with, for example:
//   python3 -I -c 'import sys; sys.path.insert(0, "Tests/ContextDistillLibTests/Oracle"); import distill_plus_converter as d; print(d._speaker_turns("  ```\nUser: hidden\n```\nUser: after"))'
// For the structured_atoms cases use d._structured_atoms(...), which returns (atoms, unsupported).
// ---------------------------------------------------------------------------

// Oracle: d._speaker_turns("  ```\nUser: hidden\n```\nUser: after")
//   -> [0: user start 23, end 34, first_line_end 34, body_start 29]
// The indented backtick opener fences 'User: hidden'. The closer at column 0 has the
// same marker, so it ends the fence, and 'User: after' is the only turn.
#[test]
fn fence_marker_speaker_turns_space_indented_backtick() {
    let turns = turns_of("  ```\nUser: hidden\n```\nUser: after");
    assert_eq!(turn_labels(&turns), vec!["23-34/34/29:user"]);
}

// Oracle: d._speaker_turns("\t~~~\nUser: hidden\n  ~~~\nUser: after")
//   -> [0: user start 24, end 35, first_line_end 35, body_start 30]
// A tab-indented tilde opener with a two-space closer. Both lines carry the tilde
// marker, so the closer ends the fence.
#[test]
fn fence_marker_speaker_turns_tab_indented_tilde() {
    let turns = turns_of("\t~~~\nUser: hidden\n  ~~~\nUser: after");
    assert_eq!(turn_labels(&turns), vec!["24-35/35/30:user"]);
}

// Oracle: d._speaker_turns("  ```\n  ~~~\nUser: hidden\n   ```\nUser: after")
//   -> [0: user start 32, end 43, first_line_end 43, body_start 38]
// Inside the backtick fence, the indented tilde line is a mismatched marker: it neither
// opens nor closes. The three-space backtick line is the true closer.
#[test]
fn fence_marker_speaker_turns_indented_mismatch_then_closer() {
    let turns = turns_of("  ```\n  ~~~\nUser: hidden\n   ```\nUser: after");
    assert_eq!(turn_labels(&turns), vec!["32-43/43/38:user"]);
}

// Oracle: d._speaker_turns("```\nUser: hidden\n```\nUser: after")
//   -> [0: user start 21, end 32, first_line_end 32, body_start 27]
// Unindented control: the same shape with no indentation.
#[test]
fn fence_marker_speaker_turns_unindented_control() {
    let turns = turns_of("```\nUser: hidden\n```\nUser: after");
    assert_eq!(turn_labels(&turns), vec!["21-32/32/27:user"]);
}

// Oracle: d._structured_atoms("  ```\ncode\n```\nAfter note.")
//   -> [0: fenced-code 0..15 '  ```\ncode\n```\n'; 1: paragraph 15..26 'After note.'], unsupported []
// The indented backtick opener and the column-0 closer share the backtick marker.
#[test]
fn fence_marker_structured_atoms_space_indented_backtick() {
    let (atoms, unsupported) = structured("  ```\ncode\n```\nAfter note.");
    assert_eq!(span_labels(&atoms), vec!["0-15:fenced-code", "15-26:paragraph"]);
    assert_eq!(atom_texts(&atoms), vec!["  ```\ncode\n```\n", "After note."]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("\t~~~\ncode\n  ~~~\nAfter note.")
//   -> [0: fenced-code 0..16 '\t~~~\ncode\n  ~~~\n'; 1: paragraph 16..27 'After note.'], unsupported []
// The tab-indented tilde opener and the two-space closer share the tilde marker.
#[test]
fn fence_marker_structured_atoms_tab_indented_tilde() {
    let (atoms, unsupported) = structured("\t~~~\ncode\n  ~~~\nAfter note.");
    assert_eq!(span_labels(&atoms), vec!["0-16:fenced-code", "16-27:paragraph"]);
    assert_eq!(atom_texts(&atoms), vec!["\t~~~\ncode\n  ~~~\n", "After note."]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("  ```\n  ~~~\ncode\n   ```\nAfter note.")
//   -> [0: fenced-code 0..24 '  ```\n  ~~~\ncode\n   ```\n'; 1: paragraph 24..35 'After note.'], unsupported []
// The indented tilde line is a mismatched marker inside the backtick fence and does not
// close it. The three-space backtick line is the true closer.
#[test]
fn fence_marker_structured_atoms_indented_mismatch_then_closer() {
    let (atoms, unsupported) = structured("  ```\n  ~~~\ncode\n   ```\nAfter note.");
    assert_eq!(span_labels(&atoms), vec!["0-24:fenced-code", "24-35:paragraph"]);
    assert_eq!(atom_texts(&atoms), vec!["  ```\n  ~~~\ncode\n   ```\n", "After note."]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("```\ncode\n```\nAfter note.")
//   -> [0: fenced-code 0..13 '```\ncode\n```\n'; 1: paragraph 13..24 'After note.'], unsupported []
// Unindented control: the same shape with no indentation.
#[test]
fn fence_marker_structured_atoms_unindented_control() {
    let (atoms, unsupported) = structured("```\ncode\n```\nAfter note.");
    assert_eq!(span_labels(&atoms), vec!["0-13:fenced-code", "13-24:paragraph"]);
    assert_eq!(atom_texts(&atoms), vec!["```\ncode\n```\n", "After note."]);
    assert!(unsupported.is_empty());
}

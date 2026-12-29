// codechi:test zit
//! Blank lines holding U+0085 or U+001C-001F in structured atoms, intent atoms and intent
//! span selection.

use super::support::{span_labels, structured};

use context_distill_lib::atoms::intent_atoms;
use context_distill_lib::selection::intent_span_selection;

// Oracle: d._structured_atoms("\x85\nFirst note.")
//   -> [0: paragraph 2..13 'First note.'], unsupported []
#[test]
fn structured_atoms_leading_nel_line_is_blank() {
    let (atoms, unsupported) = structured("\u{85}\nFirst note.");
    assert_eq!(span_labels(&atoms), vec!["2-13:paragraph"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("First note.\n\x85\nSecond note.")
//   -> [0: paragraph 0..12 'First note.\n'; 1: paragraph 14..26 'Second note.']
#[test]
fn structured_atoms_nel_line_breaks_paragraph() {
    let (atoms, unsupported) = structured("First note.\n\u{85}\nSecond note.");
    assert_eq!(span_labels(&atoms), vec!["0-12:paragraph", "14-26:paragraph"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("First note.\n\x1c\nSecond note.")
//   -> [0: paragraph 0..12 'First note.\n'; 1: paragraph 14..26 'Second note.']
#[test]
fn structured_atoms_unit_separator_line_breaks_paragraph() {
    let (atoms, unsupported) = structured("First note.\n\u{1C}\nSecond note.");
    assert_eq!(span_labels(&atoms), vec!["0-12:paragraph", "14-26:paragraph"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("    code one\n\x1c\n    code two")
//   -> [0: indented-code 0..27 whole text], unsupported []
#[test]
fn structured_atoms_unit_separator_line_keeps_indented_code_block() {
    let (atoms, unsupported) = structured("    code one\n\u{1C}\n    code two");
    assert_eq!(span_labels(&atoms), vec!["0-27:indented-code"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("- item one\n\x1c\n  continued")
//   -> [0: list-item 0..24 whole text], unsupported []
#[test]
fn structured_atoms_unit_separator_line_keeps_list_item() {
    let (atoms, unsupported) = structured("- item one\n\u{1C}\n  continued");
    assert_eq!(span_labels(&atoms), vec!["0-24:list-item"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._structured_atoms("Client --> Server\n\x1c\nServer --> DB")
//   -> [0: diagram 0..33 whole text], unsupported []
#[test]
fn structured_atoms_unit_separator_line_keeps_diagram() {
    let (atoms, unsupported) = structured("Client --> Server\n\u{1C}\nServer --> DB");
    assert_eq!(span_labels(&atoms), vec!["0-33:diagram"]);
    assert!(unsupported.is_empty());
}

// Oracle: d._intent_atoms("\n\nUser: What is the Q3 budget?\nAssistant: The budget is 40k.")
//   -> [0: substantive-user-turn 2..31; 1: answer-paragraph 31..60], unsupported []
// The two leading newlines are whitespace, so no dialogue-prefix atom is emitted.
#[test]
fn intent_atoms_newline_prefix_is_not_dialogue_context() {
    let result = intent_atoms("\n\nUser: What is the Q3 budget?\nAssistant: The budget is 40k.");
    assert_eq!(
        span_labels(&result.atoms),
        vec!["2-31:substantive-user-turn", "31-60:answer-paragraph"]
    );
    assert!(result.unsupported.is_empty());
}

// Oracle: d.intent_span("\x85", "")
//   -> core '', selected spans [], empty_core True, unsupported []
#[test]
fn intent_span_nel_only_source_has_empty_core() {
    let result = intent_span_selection("\u{85}", 0);
    assert!(result.compact_core.is_empty());
}

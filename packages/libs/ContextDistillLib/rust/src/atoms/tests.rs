// codechi:test zit
//! Unit tests for the atoms module.

use serde_json::Value;
use super::intent_atom::IntentAtom;
use super::heading_level::heading_level;
use super::indent_width::indent_width;
use super::intent_atoms::intent_atoms;
use super::is_list_line::is_list_line;
use super::known_speaker::known_speaker;
use super::normalized_atom_text::normalized_atom_text;
use super::physical_lines::physical_lines;
use super::sentence_spans::sentence_spans;
use super::structured_atoms::structured_atoms;

#[test]
fn g16_normalized_atom_text() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json");
    let vectors: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = vectors["sections"]["normalized_atom_text"].as_array().unwrap();
    assert_eq!(cases.len(), 42);
    let mut failures = Vec::new();
    for case in cases {
        let input = &case["input"];
        let text = input["text"].as_str().unwrap().to_string();
        let atom = IntentAtom {
            atom_id: 0, start: 0, end: text.chars().count(), text,
            kind: input["kind"].as_str().unwrap().to_string(),
            speaker: None, dependencies: vec![], hard_required: false,
        };
        let actual = normalized_atom_text(&atom);
        let expected = case["expected"].as_str().unwrap();
        if actual != expected {
            failures.push(format!("{}: expected {expected:?}, got {actual:?}", case["name"]));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn test_physical_lines_basic() {
    let src: Vec<char> = "hello\nworld\n".chars().collect();
    let lines = physical_lines(&src, 0, src.len());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], (0, 6, "hello".to_string()));
    assert_eq!(lines[1], (6, 12, "world".to_string()));
}

#[test]
fn test_physical_lines_no_trailing_newline() {
    let src: Vec<char> = "foo\nbar".chars().collect();
    let lines = physical_lines(&src, 0, src.len());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].2, "foo");
    assert_eq!(lines[1].2, "bar");
}

#[test]
fn test_known_speaker_user() {
    let result = known_speaker("user: hello world");
    assert!(result.is_some());
    let (spk, body) = result.unwrap();
    assert_eq!(spk, "user");
    assert_eq!(body, 6); // "user: " = 6 chars
}

#[test]
fn test_known_speaker_unknown() {
    assert!(known_speaker("alice: hello").is_none());
}

#[test]
fn test_heading_level_markdown() {
    assert_eq!(heading_level("## Hello"), Some(2));
    assert_eq!(heading_level("### World"), Some(3));
}

#[test]
fn test_heading_level_bold() {
    assert_eq!(heading_level("**Bold Heading**"), Some(7));
}

#[test]
fn test_is_list_line() {
    assert!(is_list_line("- item"));
    assert!(is_list_line("* item"));
    assert!(is_list_line("1. item"));
    assert!(!is_list_line("plain text"));
}

#[test]
fn test_indent_width() {
    assert_eq!(indent_width("  hello"), 2);
    assert_eq!(indent_width("\thello"), 4);
    assert_eq!(indent_width("    hello"), 4);
}

#[test]
fn test_sentence_spans_basic() {
    let para = "Hello world. This is a test.";
    let spans = sentence_spans(para, 0);
    assert!(spans.len() >= 1, "expected at least 1 span, got {:?}", spans);
}

#[test]
fn test_structured_atoms_simple() {
    let src = "Hello world. This is a test.\n\nAnother paragraph.\n";
    let chars: Vec<char> = src.chars().collect();
    let (atoms, unsup) = structured_atoms(&chars, 0, chars.len());
    assert!(atoms.len() >= 1, "expected atoms, got empty");
    assert!(unsup.is_empty());
    // All atom texts must match source exactly.
    for atom in &atoms {
        let expected: String = chars[atom.start..atom.end].iter().collect();
        assert_eq!(atom.text, expected, "atom text mismatch at id={}", atom.atom_id);
    }
}

#[test]
fn test_intent_atoms_document_mode() {
    let src = "Hello world. This is a test.\n\nAnother paragraph.\n";
    let result = intent_atoms(src);
    assert_eq!(result.mode, "document");
    assert!(!result.atoms.is_empty());
}

#[test]
fn test_intent_atoms_dialogue_mode() {
    let src = "user: What is the answer?\nassistant: The answer is 42.\nuser: Thank you.\nassistant: You're welcome.\n";
    let result = intent_atoms(src);
    assert_eq!(result.mode, "genuine-dialogue", "mode was: {}", result.mode);
}

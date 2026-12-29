// codechi:test zit
//! Unit tests for the selection module.

use std::collections::HashSet;
use crate::atoms::IntentAtom;
use super::intent_span_selection::intent_span_selection;
use super::overlap_permille::overlap_permille;
use super::selection_bytes::selection_bytes;
use super::sentence_initial::sentence_initial;

#[test]
fn test_sentence_initial_bof() {
    // Position 0 is always sentence-initial.
    let chars: Vec<char> = "Hello".chars().collect();
    assert!(sentence_initial(&chars, 0));
}

#[test]
fn test_sentence_initial_after_period() {
    let chars: Vec<char> = "One. Two".chars().collect();
    // "T" at index 5 is after ". " → sentence-initial.
    assert!(sentence_initial(&chars, 5));
}

#[test]
fn test_sentence_initial_mid_sentence() {
    let chars: Vec<char> = "Hello world".chars().collect();
    // "w" at index 6 is mid-sentence.
    assert!(!sentence_initial(&chars, 6));
}

#[test]
fn test_sentence_initial_after_newline() {
    let chars: Vec<char> = "Line1\nLine2".chars().collect();
    // "L" at index 6 (start of second line) is sentence-initial.
    assert!(sentence_initial(&chars, 6));
}

#[test]
fn test_overlap_permille_empty() {
    let a: HashSet<String> = HashSet::new();
    let b: HashSet<String> = ["x".to_string()].into_iter().collect();
    assert_eq!(overlap_permille(&a, &b), 0);
}

#[test]
fn test_overlap_permille_full() {
    let a: HashSet<String> = ["a".to_string(), "b".to_string()].into_iter().collect();
    let b = a.clone();
    // intersection=2, union=2 → 2*1000//2 = 1000
    assert_eq!(overlap_permille(&a, &b), 1000);
}

#[test]
fn test_overlap_permille_half() {
    let a: HashSet<String> = ["a".to_string(), "b".to_string()].into_iter().collect();
    let b: HashSet<String> = ["b".to_string(), "c".to_string()].into_iter().collect();
    // intersection=1 {"b"}, union=3 {"a","b","c"} → 1*1000//3 = 333
    assert_eq!(overlap_permille(&a, &b), 333);
}

#[test]
fn test_selection_bytes_empty() {
    let chars: Vec<char> = "hello world".chars().collect();
    let atoms: Vec<IntentAtom> = Vec::new();
    let sel: HashSet<usize> = HashSet::new();
    assert_eq!(selection_bytes(&chars, &atoms, &sel), 0);
}

#[test]
fn test_intent_span_selection_smoke() {
    // Minimal smoke test: short document should produce non-empty core.
    let source = "Hello world. This is a test.";
    let result = intent_span_selection(source, 0);
    assert!(!result.compact_core.is_empty());
    assert!(!result.selected_source_spans.is_empty());
}

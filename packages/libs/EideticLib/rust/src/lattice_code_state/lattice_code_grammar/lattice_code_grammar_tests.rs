// codechi:test zit
use super::*;

// ── LatticeCodeGrammar ───────────────────────────────────────────────

#[test]
fn grammar_accepts_three_digit_code() {
    assert!(LatticeCodeGrammar::is_well_formed("540"));
}

#[test]
fn grammar_accepts_extension() {
    assert!(LatticeCodeGrammar::is_well_formed("540.137"));
    assert!(LatticeCodeGrammar::is_well_formed("000.00000000")); // max 8 ext digits
}

#[test]
fn grammar_rejects_short_integer_part() {
    assert!(!LatticeCodeGrammar::is_well_formed("54"));
}

#[test]
fn grammar_rejects_long_integer_part() {
    assert!(!LatticeCodeGrammar::is_well_formed("5400"));
}

#[test]
fn grammar_rejects_trailing_dot() {
    assert!(!LatticeCodeGrammar::is_well_formed("540."));
}

#[test]
fn grammar_rejects_overlong_extension() {
    // 9 digits after the dot exceeds MAX_EXTENSION_DIGITS (8).
    assert!(!LatticeCodeGrammar::is_well_formed("540.123456789"));
}

#[test]
fn grammar_rejects_non_digit() {
    assert!(!LatticeCodeGrammar::is_well_formed("54a"));
    assert!(!LatticeCodeGrammar::is_well_formed("540.1a"));
}

#[test]
fn grammar_rejects_empty_string() {
    assert!(!LatticeCodeGrammar::is_well_formed(""));
}

#[test]
fn grammar_max_extension_digits_is_eight() {
    // Locks the constant against accidental drift.
    assert_eq!(LatticeCodeGrammar::MAX_EXTENSION_DIGITS, 8);
}

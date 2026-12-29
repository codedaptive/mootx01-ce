// codechi:test zit
use super::*;

// ── classify — top-level function ────────────────────────────────────

#[test]
fn classify_re_export_works() {
    let known: HashSet<String> = ["100".to_string()].into();
    let state = classify("100", &known);
    assert_eq!(state, LatticeCodeState::Known("100".to_string()));
}

#[test]
fn classify_re_export_malformed() {
    let state = classify("bogus", &HashSet::new());
    assert_eq!(state, LatticeCodeState::Malformed("bogus".to_string()));
}

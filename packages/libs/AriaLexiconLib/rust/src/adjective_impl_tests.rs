// codechi:test zit
use super::*;

#[test]
fn adjective_count_is_four() {
    assert_eq!(Adjective::ALL.len(), 4);
}

#[test]
fn serde_adjective_wire_strings_match_as_str() {
    for adj in Adjective::ALL {
        let json = serde_json::to_string(&adj).expect("serialize");
        let expected = format!("\"{}\"", adj.as_str());
        assert_eq!(json, expected, "Adjective::{:?} serde mismatch", adj);
    }
}

// A mismatch here mis-labels adjectives in the JSON lexicon payload that moot-mgr builds.
#[test]
fn adjective_as_str_wire_conformance() {
    assert_eq!(Adjective::State.as_str(),         "state");
    assert_eq!(Adjective::Trust.as_str(),         "trust");
    assert_eq!(Adjective::Sensitivity.as_str(),   "sensitivity");
    assert_eq!(Adjective::Exportability.as_str(), "exportability");
    assert_eq!(Adjective::ALL.len(), 4);
    let all_strs: Vec<&str> = Adjective::ALL.iter().map(|a| a.as_str()).collect();
    let expected = ["state", "trust", "sensitivity", "exportability"];
    assert_eq!(all_strs, expected);
}

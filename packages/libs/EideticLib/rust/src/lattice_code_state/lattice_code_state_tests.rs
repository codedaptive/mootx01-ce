// codechi:test zit
use super::*;

#[test]
fn pending_code_round_trips_through_json() {
    // A pending code round-trips intact through storage (EIDETICLIB_SPEC I-7).
    let original = LatticeCodeState::Pending("999.42".to_string());
    let json = serde_json::to_string(&original).expect("serialize");
    let decoded: LatticeCodeState = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, original);
    assert_eq!(decoded.raw_code(), "999.42");
}

#[test]
fn known_code_round_trips_through_json() {
    let original = LatticeCodeState::Known("540.137".to_string());
    let json = serde_json::to_string(&original).expect("serialize");
    let decoded: LatticeCodeState = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, original);
}

#[test]
fn raw_code_exposes_input_for_every_state() {
    assert_eq!(LatticeCodeState::Known("540".to_string()).raw_code(), "540");
    assert_eq!(LatticeCodeState::Pending("999.9".to_string()).raw_code(), "999.9");
    assert_eq!(LatticeCodeState::Malformed("xyz".to_string()).raw_code(), "xyz");
}

#[test]
fn lattice_code_state_wire_shape_conformance() {
    // Locks the wire shape: a `state` key and a `code` key (adjacent tagging).
    let pending = LatticeCodeState::Pending("999.42".to_string());
    let json = serde_json::to_string(&pending).expect("serialize");
    assert_eq!(json, r#"{"state":"pending","code":"999.42"}"#);

    let known = LatticeCodeState::Known("540".to_string());
    let json = serde_json::to_string(&known).expect("serialize");
    assert_eq!(json, r#"{"state":"known","code":"540"}"#);

    let malformed = LatticeCodeState::Malformed("xyz".to_string());
    let json = serde_json::to_string(&malformed).expect("serialize");
    assert_eq!(json, r#"{"state":"malformed","code":"xyz"}"#);
}

// codechi:test zit
use super::*;

#[test]
fn trust_value_wire_strings_round_trip() {
    let cases = [
        (TrustValue::Verbatim, "verbatim"),
        (TrustValue::Observed, "observed"),
        (TrustValue::Imported, "imported"),
        (TrustValue::Canonical, "canonical"),
        (TrustValue::Derived, "derived"),
        (TrustValue::Proposed, "proposed"),
        (TrustValue::Ambient, "ambient"),
    ];
    assert_eq!(cases.map(|(trust, _)| trust), TrustValue::ALL);
    for (trust, lit) in cases {
        assert_eq!(trust.as_str(), lit);
        let json = serde_json::to_string(&trust).unwrap();
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<TrustValue>(&json).unwrap(), trust);
    }
}

#[test]
fn trust_value_undeclared_name_does_not_decode() {
    assert!(serde_json::from_str::<TrustValue>("\"trusted\"").is_err());
}

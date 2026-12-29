// codechi:test zit
use genius_locus_kit::signal_read::SignalScope;
use super::support::fixture;

#[test]
fn strict_scope_wire_contract() {
    let f = fixture();
    let expected = [SignalScope::Estate, SignalScope::Wing("wing-1".into()), SignalScope::Room("room-1".into())];
    assert_eq!(f.valid_scope_json.len(), expected.len());
    for (json, scope) in f.valid_scope_json.iter().zip(expected) {
        let decoded: SignalScope = serde_json::from_str(json).unwrap();
        assert_eq!(decoded, scope);
        let round_trip: SignalScope = serde_json::from_str(&serde_json::to_string(&decoded).unwrap()).unwrap();
        assert_eq!(round_trip, scope);
    }
    for json in &f.invalid_scope_json {
        assert!(serde_json::from_str::<SignalScope>(json).is_err(), "malformed scope must reject: {json}");
    }
}

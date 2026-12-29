// codechi:test zut
use super::*;

#[test]
fn adjective_wire_strings_round_trip() {
    let cases = [
        (Adjective::State, "state"),
        (Adjective::Trust, "trust"),
        (Adjective::Sensitivity, "sensitivity"),
        (Adjective::Exportability, "exportability"),
    ];
    assert_eq!(cases.map(|(adjective, _)| adjective), Adjective::ALL);
    for (adjective, lit) in cases {
        let json = serde_json::to_string(&adjective).unwrap();
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<Adjective>(&json).unwrap(), adjective);
    }
}

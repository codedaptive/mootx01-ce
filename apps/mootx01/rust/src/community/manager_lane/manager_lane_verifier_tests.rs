// codechi:test zut
use super::*;
use serde_json::json;

#[test]
fn json_encoding_uses_exactly_the_contract_fields_and_base64() {
    let verifier = ManagerLaneVerifier {
        algorithm: "scram-sha-256".into(), iterations: 600_000,
        salt: vec![0, 1, 2], stored_key: vec![255, 254], server_key: vec![16, 32, 48],
    };
    assert_eq!(serde_json::to_value(verifier).unwrap(), json!({
        "algorithm": "scram-sha-256", "iterations": 600000, "salt": "AAEC",
        "storedKey": "//4=", "serverKey": "ECAw"
    }));
}

#[test]
fn json_round_trip_preserves_each_field() {
    let input = r#"{"algorithm":"scram-sha-256","iterations":600000,"salt":"AAEC","storedKey":"//4=","serverKey":"ECAw"}"#;
    let decoded: ManagerLaneVerifier = serde_json::from_str(input).unwrap();
    assert_eq!(decoded.algorithm, "scram-sha-256");
    assert_eq!(decoded.iterations, 600_000);
    assert_eq!(decoded.salt, [0, 1, 2]);
    assert_eq!(decoded.stored_key, [255, 254]);
    assert_eq!(decoded.server_key, [16, 32, 48]);
    let again: ManagerLaneVerifier = serde_json::from_slice(&serde_json::to_vec(&decoded).unwrap()).unwrap();
    assert_eq!(again, decoded);
}

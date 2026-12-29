// codechi:test zit
use super::client_final::client_final;
use super::manager_lane_keys::ManagerLaneKeys;
use super::scram_vectors_tests_support::{bytes, text, vectors};
use super::server_first::ServerFirst;

#[test]
fn rfc7677_vector_client_final() {
    let v = vectors();
    let v = &v["rfc7677"];
    let keys = ManagerLaneKeys {
        client_key: bytes(&v["clientKey"]).try_into().unwrap(),
        stored_key: bytes(&v["storedKey"]).try_into().unwrap(),
        server_key: bytes(&v["serverKey"]).try_into().unwrap(),
    };
    let first = ServerFirst {
        raw: text(&v["serverFirst"]).into(),
        nonce: "rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0".into(),
        salt: bytes(&v["salt"]), iterations: 4096,
    };
    let result = client_final(&keys, text(&v["clientFirstBare"]), &first);
    assert_eq!(result.message, text(&v["clientFinal"]));
    assert_eq!(result.server_signature.as_slice(), bytes(&v["serverSignature"]));
}

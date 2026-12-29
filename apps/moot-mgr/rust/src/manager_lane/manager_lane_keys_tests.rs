// codechi:test zit
use super::manager_lane_keys::ManagerLaneKeys;
use super::scram_vectors_tests_support::{bytes, vectors};

#[test]
fn rfc7677_vector_keys() {
    let v = vectors();
    let v = &v["rfc7677"];
    let salted: [u8; 32] = bytes(&v["saltedPassword"]).try_into().unwrap();
    let keys = ManagerLaneKeys::from_salted_password(&salted);
    assert_eq!(keys.client_key.as_slice(), bytes(&v["clientKey"]));
    assert_eq!(keys.stored_key.as_slice(), bytes(&v["storedKey"]));
    assert_eq!(keys.server_key.as_slice(), bytes(&v["serverKey"]));
}

#[test]
fn debug_redacts_keys() {
    let keys = ManagerLaneKeys { client_key: [1; 32], stored_key: [2; 32], server_key: [3; 32] };
    assert_eq!(format!("{keys:?}"), "ManagerLaneKeys(<redacted>)");
}

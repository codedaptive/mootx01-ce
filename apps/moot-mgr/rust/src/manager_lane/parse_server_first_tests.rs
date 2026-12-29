// codechi:test zit
use super::manager_lane_error::ManagerLaneError;
use super::parse_server_first::parse_server_first;
use super::scram_vectors_tests_support::{text, vectors};

#[test]
fn rejects_invalid_server_first() {
    let v = vectors();
    let v = &v["invalidServerFirst"];
    for raw in v["cases"].as_array().unwrap() {
        assert!(matches!(parse_server_first(text(raw), text(&v["clientNonce"])), Err(ManagerLaneError::BadResponse)), "{raw}");
    }
}

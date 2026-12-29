// codechi:test zit
use super::manager_lane_error::ManagerLaneError;
use super::scram_vectors_tests_support::{bytes, text, vectors};
use super::verify_server_final::verify_server_final;

#[test]
fn rfc7677_vector_server_final() {
    let v = vectors();
    let v = &v["rfc7677"];
    assert_eq!(verify_server_final(text(&v["serverFinal"]), &bytes(&v["serverSignature"])), Ok(()));
}

#[test]
fn rejects_unverified_server_final() {
    let v = vectors();
    let v = &v["unverifiedServerFinal"];
    for case in v["cases"].as_array().unwrap() {
        assert_eq!(verify_server_final(text(case), &bytes(&v["expected"])), Err(ManagerLaneError::DaemonNotVerified));
    }
}

#[test]
fn rejects_non_sha256_server_final() {
    let v = vectors();
    let v = &v["nonSha256ServerFinal"];
    assert_eq!(verify_server_final(text(&v["serverFinal"]), &bytes(&v["expected"])), Err(ManagerLaneError::DaemonNotVerified));
}

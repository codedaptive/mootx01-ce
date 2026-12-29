// codechi:test zit
use super::manager_lane_client_defaults::derive_salted_password;
use super::scram_vectors_tests_support::{bytes, text, vectors};

#[test]
fn production_derive_matches_shared_salted_password_vector() {
    let vectors = vectors();
    let vector = &vectors["rfc7677"];
    let iterations = vector["iterations"].as_u64().unwrap().try_into().unwrap();
    let actual = derive_salted_password(text(&vector["password"]), &bytes(&vector["salt"]), iterations).unwrap();
    assert_eq!(actual.as_slice(), bytes(&vector["saltedPassword"]));
}

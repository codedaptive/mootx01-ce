// codechi:test zit
use super::client_first_bare::client_first_bare;
use super::scram_vectors_tests_support::{text, vectors};

#[test]
fn rfc7677_vector_client_first_bare() {
    let v = vectors();
    let v = &v["rfc7677"];
    assert_eq!(client_first_bare(text(&v["username"]), text(&v["clientNonce"])), text(&v["clientFirstBare"]));
}

#[test]
fn saslname_escaping() {
    let v = vectors();
    for case in v["saslnameEscaping"].as_array().unwrap() {
        assert_eq!(client_first_bare(text(&case["username"]), text(&case["nonce"])), text(&case["clientFirstBare"]));
    }
}

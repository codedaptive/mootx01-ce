// codechi:test zut
use super::digest::digest;

#[test]
fn borrowed_digest_matches_swift_contract_vector() {
    assert_eq!(digest(), "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47");
}

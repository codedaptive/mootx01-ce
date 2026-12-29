// codechi:test rit
use super::*;
use hmac::Mac;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// RFC 4231 test case 6: a 131-byte key, longer than the 64-byte block, so
/// it pins the crate's own long-key handling.
#[test]
fn rfc_4231_case_6_key_longer_than_a_block() {
    let mac = keyed_hmac_sha256(&[0xaa; 131]).unwrap();
    let tag = mac.chain_update(b"Test Using Larger Than Block-Size Key - Hash Key First").finalize().into_bytes();
    assert_eq!(hex(&tag), "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");
}

/// A clone carries the key: RFC 4231 test case 2 through a cloned instance.
#[test]
fn clone_keeps_the_key() {
    let keyed = keyed_hmac_sha256(b"Jefe").unwrap();
    let tag = keyed.clone().chain_update(b"what do ya want for nothing?").finalize().into_bytes();
    assert_eq!(hex(&tag), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
}

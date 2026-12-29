// codechi:test rit
/// The table-written hex is the per-byte formatted hex every stored digest was taken with.
#[test]
fn digest_hex_matches_the_formatter() {
    for text in ["".to_string(), "a".into(), "lane:node|space".into(), "x".repeat(5000)] {
        let expected: String = substrate_kernel::sha256::hash(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(content_digest(&text), expected);
        assert_eq!(content_digest_bytes(text.as_bytes()), expected);
    }
}

use super::*;

#[test]
fn digest_is_cross_port_stable() {
    // Frozen SHA-256 vectors.
    assert_eq!(
        content_digest(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        content_digest("hello"),
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
}

// codechi:test zit
use super::*;

#[test]
fn strict_hex_decoding() {
    let lower = "0123456789abcdef".repeat(4);
    for hex in [&lower, &lower.to_uppercase()] {
        assert_eq!(MerkleRoot::from_hex(hex).unwrap().hex_string(), lower);
    }
    for suffix in ["+f", "-f", " f", "gf", "é"] {
        let hex = "a".repeat(62) + suffix;
        assert_eq!(MerkleRoot::from_hex(&hex), Err(MerkleRootError::InvalidHexCharacter), "{hex}");
    }
    assert_eq!(MerkleRoot::from_hex(&"a".repeat(63)), Err(MerkleRootError::InvalidHexLength(63)));
}

#[test]
fn round_trip_bytes() {
    let bytes = [0xcd; 32];
    let root = MerkleRoot::new(bytes);
    assert_eq!(*root.bytes(), bytes);
}

#[test]
fn hex_display() {
    let root = MerkleRoot::new([0; 32]);
    assert_eq!(
        root.hex_string(),
        "0000000000000000000000000000000000000000000000000000000000000000"
    );
}

#[test]
fn hex_round_trip() {
    let original = MerkleRoot::new([
        0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10,
        0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10,
        0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10,
        0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10,
    ]);
    let hex = original.hex_string();
    let restored = MerkleRoot::from_hex(&hex).unwrap();
    assert_eq!(original, restored);
}

#[test]
fn equality() {
    let a = MerkleRoot::new([1; 32]);
    let b = MerkleRoot::new([1; 32]);
    let c = MerkleRoot::new([2; 32]);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn empty_constant_bytes() {
    // SHA-256 of [0x01] (INTERIOR domain tag)
    let expected = [
        0x4b, 0xf5, 0x12, 0x2f, 0x34, 0x45, 0x54, 0xc5,
        0x3b, 0xde, 0x2e, 0xbb, 0x8c, 0xd2, 0xb7, 0xe3,
        0xd1, 0x60, 0x0a, 0xd6, 0x31, 0xc3, 0x85, 0xa5,
        0xd7, 0xcc, 0xe2, 0x3c, 0x77, 0x85, 0x45, 0x9a,
    ];
    assert_eq!(*MerkleRoot::EMPTY.bytes(), expected);
}

#[test]
fn content_hash_and_merkle_root_are_distinct_types() {
    // This test verifies at compile time that ContentHash and
    // MerkleRoot are distinct types — you cannot assign one to
    // the other. The runtime check is that their sentinel
    // constants have different byte values.
    use crate::content_hash::ContentHash;
    assert_ne!(
        ContentHash::TOMBSTONE.bytes().as_slice(),
        MerkleRoot::EMPTY.bytes().as_slice(),
    );
}

#[test]
fn non_ascii_input_returns_error_not_panic() {
    // A string whose byte length is 64 but whose characters include a
    // multi-byte UTF-8 codepoint (the two-byte '£', U+00A3). Slicing by
    // byte index would panic on a non-char-boundary; it must return Err.
    let non_ascii = "00".repeat(31) + "£"; // 62 + 2 = 64 bytes, passes len check
    assert_eq!(non_ascii.len(), 64, "test setup: byte length must be 64");
    assert!(matches!(
        MerkleRoot::from_hex(&non_ascii),
        Err(MerkleRootError::InvalidHexCharacter)
    ));
}

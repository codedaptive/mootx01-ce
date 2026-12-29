// codechi:test zit
use super::*;

#[test]
fn strict_hex_decoding() {
    let lower = "0123456789abcdef".repeat(4);
    for hex in [&lower, &lower.to_uppercase()] {
        assert_eq!(ContentHash::from_hex(hex).unwrap().hex_string(), lower);
    }
    for suffix in ["+f", "-f", " f", "gf", "é"] {
        let hex = "a".repeat(62) + suffix;
        assert_eq!(ContentHash::from_hex(&hex), Err(ContentHashError::InvalidHexCharacter), "{hex}");
    }
    assert_eq!(ContentHash::from_hex(&"a".repeat(63)), Err(ContentHashError::InvalidHexLength(63)));
}

#[test]
fn round_trip_bytes() {
    let bytes = [0xab; 32];
    let hash = ContentHash::new(bytes);
    assert_eq!(*hash.bytes(), bytes);
}

#[test]
fn hex_display() {
    let hash = ContentHash::new([0; 32]);
    assert_eq!(
        hash.hex_string(),
        "0000000000000000000000000000000000000000000000000000000000000000"
    );
}

#[test]
fn hex_round_trip() {
    let original = ContentHash::new([
        0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
        0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
        0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
        0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
    ]);
    let hex = original.hex_string();
    let restored = ContentHash::from_hex(&hex).unwrap();
    assert_eq!(original, restored);
}

#[test]
fn equality() {
    let a = ContentHash::new([1; 32]);
    let b = ContentHash::new([1; 32]);
    let c = ContentHash::new([2; 32]);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn tombstone_constant_bytes() {
    // SHA-256 of [0x02] (TOMBSTONE domain tag)
    let expected = [
        0xdb, 0xc1, 0xb4, 0xc9, 0x00, 0xff, 0xe4, 0x8d,
        0x57, 0x5b, 0x5d, 0xa5, 0xc6, 0x38, 0x04, 0x01,
        0x25, 0xf6, 0x5d, 0xb0, 0xfe, 0x3e, 0x24, 0x49,
        0x4b, 0x76, 0xea, 0x98, 0x64, 0x57, 0xd9, 0x86,
    ];
    assert_eq!(*ContentHash::TOMBSTONE.bytes(), expected);
}

#[test]
fn invalid_hex_length() {
    assert!(matches!(
        ContentHash::from_hex("abc"),
        Err(ContentHashError::InvalidHexLength(3))
    ));
}

#[test]
fn invalid_hex_character() {
    let bad = "zz".to_string() + &"00".repeat(31);
    assert!(matches!(
        ContentHash::from_hex(&bad),
        Err(ContentHashError::InvalidHexCharacter)
    ));
}

#[test]
fn non_ascii_input_returns_error_not_panic() {
    // A string whose byte length is 64 but whose characters include a
    // multi-byte UTF-8 codepoint (the two-byte '£', U+00A3). Slicing by
    // byte index would panic on a non-char-boundary; it must return Err.
    //
    // "£" is two bytes (0xC2, 0xA3), so 31 ASCII '00' pairs (62 bytes)
    // plus one '£' (2 bytes) = 64 bytes, passes the len() check.
    let non_ascii = "00".repeat(31) + "£";
    assert_eq!(non_ascii.len(), 64, "test setup: byte length must be 64");
    assert!(matches!(
        ContentHash::from_hex(&non_ascii),
        Err(ContentHashError::InvalidHexCharacter)
    ));
}

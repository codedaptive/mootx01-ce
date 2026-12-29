// codechi:test zit
use super::*;

#[test]
fn strict_uuid_decoding() {
    let canonical = "00112233-4455-6677-8899-AABBCCDDEEFF";
    for text in [canonical.to_string(), canonical.to_lowercase()] {
        assert_eq!(SnapshotId::from_uuid_string(&text).unwrap().uuid_string(), canonical);
    }
    for text in [
        "00112233445566778899AABBCCDDEEFF",
        "0011223-34455-6677-8899-AABBCCDDEEFF",
        "+0112233-4455-6677-8899-AABBCCDDEEFF",
        "00112233-4455-6677-8899-AABBCCDDEEFF0",
        "g0112233-4455-6677-8899-AABBCCDDEEFF",
        "00112233-4455-6677-8899-AABBCCDDEEé",
    ] {
        assert_eq!(SnapshotId::from_uuid_string(text), Err(SnapshotIdError::InvalidUUID(text.to_string())), "{text}");
    }
}

#[test]
fn round_trip_bytes() {
    let bytes = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
                 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10];
    let id = SnapshotId::from_bytes(bytes);
    assert_eq!(*id.bytes(), bytes);
}

#[test]
fn uuid_string_round_trip() {
    let uuid_str = "550E8400-E29B-41D4-A716-446655440000";
    let id = SnapshotId::from_uuid_string(uuid_str).unwrap();
    assert_eq!(id.uuid_string(), uuid_str);
}

#[test]
fn uuid_string_lowercase_input() {
    let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
    let id = SnapshotId::from_uuid_string(uuid_str).unwrap();
    // Output is uppercase per UUID convention
    assert_eq!(id.uuid_string(), "550E8400-E29B-41D4-A716-446655440000");
}

#[test]
fn equality() {
    let a = SnapshotId::from_bytes([1; 16]);
    let b = SnapshotId::from_bytes([1; 16]);
    let c = SnapshotId::from_bytes([2; 16]);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn invalid_uuid_string() {
    assert!(SnapshotId::from_uuid_string("not-a-uuid").is_err());
}

#[test]
fn non_ascii_input_returns_error_not_panic() {
    // Replacing the final two hex digits with a two-byte UTF-8 character
    // preserves the 36-byte length, but must fail the ASCII digit check.
    let exact = "00112233-4455-6677-8899-AABBCCDDEE".to_string() + "é";
    assert_eq!(exact.len(), 36, "test setup: byte length must be 36");
    assert!(SnapshotId::from_uuid_string(&exact).is_err());
}

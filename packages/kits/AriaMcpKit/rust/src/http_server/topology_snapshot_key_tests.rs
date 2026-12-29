// codechi:test zut
use super::topology_snapshot_key::topology_snapshot_key;

/// The topology snapshot key is the uppercase hyphenated estate id (twin of Swift
/// `topologySnapshotKeyIsTheUppercaseHyphenatedEstateID`). The bytes are those of
/// 6ba7b810-9dad-11d1-80b4-00c04fd430c8, whose lowercase form differs from its uppercase.
#[test]
fn topology_snapshot_key_is_the_uppercase_hyphenated_estate_id() {
    let bytes: [u8; 16] = [
        0x6b, 0xa7, 0xb8, 0x10, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4,
        0x30, 0xc8,
    ];
    let key = topology_snapshot_key(bytes);
    assert_eq!(key, "6BA7B810-9DAD-11D1-80B4-00C04FD430C8");
    assert_ne!(key, key.to_lowercase());
}

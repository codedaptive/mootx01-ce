// codechi:test rit
use super::*;
use genius_locus_kit::EstateHandle;
use uuid::{Uuid, Version};

#[test]
fn community_provider_state_for_preserves_the_estate_uuid() {
    let handle = EstateHandle::new(
        [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
         0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe],
        0,
        100,
    )
    .unwrap();
    let expected = Uuid::parse_str("01234567-89ab-cdef-1032-547698badcfe").unwrap();

    assert_eq!(community_provider_state_for(&handle).estate_identifier, expected);
    assert_eq!(community_provider_state_for(&handle).estate_identifier, expected);
}

#[test]
fn community_provider_state_for_mints_distinct_v4_instance_ids() {
    let handle = EstateHandle::new([0; 16], 0, 100).unwrap();
    let first = community_provider_state_for(&handle).instance_identifier;
    let second = community_provider_state_for(&handle).instance_identifier;

    assert_ne!(first, second);
    assert_eq!(first.get_version(), Some(Version::Random));
    assert_eq!(second.get_version(), Some(Version::Random));
}

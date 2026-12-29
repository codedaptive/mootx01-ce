// codechi:test zut
use crate::drawer_operational::DrawerFeatureFlags;

#[test]
fn feature_flag_constants_match_bit_positions() {
    // Cookbook §2.4: feature_flags at bits 12-23.
    assert_eq!(DrawerFeatureFlags::HAS_ATTACHMENTS, 1 << 12);
    assert_eq!(DrawerFeatureFlags::HAS_VOICE, 1 << 13);
    assert_eq!(DrawerFeatureFlags::HAS_IMAGE, 1 << 14);
    assert_eq!(DrawerFeatureFlags::HAS_LINKS, 1 << 15);
    assert_eq!(DrawerFeatureFlags::IS_PINNED, 1 << 16);
    assert_eq!(DrawerFeatureFlags::IS_KEYSTONE, 1 << 17);
    assert_eq!(DrawerFeatureFlags::IS_LOCKED_ZONE, 1 << 18);
    // Cookbook §2.4.1: bit 19 is assigned.
    assert_eq!(DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION, 1 << 19);
    assert_eq!(DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION, 524288);
    assert_eq!(DrawerFeatureFlags::FIELD_MASK, 0xFFF000);
    assert_eq!(DrawerFeatureFlags::IS_VAULT_CLASS, 1 << 30);
    assert_eq!(DrawerFeatureFlags::CAPTURE_MASK, 0xFFF000 | (1 << 30));
    assert_eq!(DrawerFeatureFlags::EVER_ACCEPTED, 1 << 31);
    assert_eq!(DrawerFeatureFlags::EVER_ACCEPTED, 2_147_483_648);
}

#[test]
fn wave2_bit_constants_in_conformance_table() {
    // Cookbook §2.8 table rows 26–28: verify wire values.
    assert_eq!(DrawerFeatureFlags::IS_VAGUE, 0x100000); // row 26
    assert_eq!(DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0x200000); // row 27
    assert_eq!(DrawerFeatureFlags::VAGUE_LEVEL_MASK, 0xC00000); // row 28
    assert_eq!(DrawerFeatureFlags::VAGUE_LEVEL_SHIFT, 22);
}

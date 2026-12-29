// codechi:test zit
// Vague tier tests (cookbook §2.4.2).

use super::sample;
use crate::drawer_operational::DrawerFeatureFlags;

#[test]
fn is_vague_is_bit_20() {
    // Cookbook §2.4.2: is_vague at bit 20 (wire value 0x100000).
    assert_eq!(DrawerFeatureFlags::IS_VAGUE, 1 << 20);
    assert_eq!(DrawerFeatureFlags::IS_VAGUE, 0x100000);
    let mut d = sample();
    assert!(!d.is_vague());
    d.operational_bitmap = DrawerFeatureFlags::IS_VAGUE;
    assert!(d.is_vague());
    // Adjacent bits must not trigger.
    d.operational_bitmap = 1 << 19;
    assert!(!d.is_vague());
    d.operational_bitmap = 1 << 21;
    assert!(!d.is_vague());
}

#[test]
fn represented_by_vague_is_bit_21() {
    // Cookbook §2.4.2: represented_by_vague at bit 21 (wire value 0x200000).
    assert_eq!(DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 1 << 21);
    assert_eq!(DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0x200000);
    let mut d = sample();
    assert!(!d.represented_by_vague());
    d.operational_bitmap = DrawerFeatureFlags::REPRESENTED_BY_VAGUE;
    assert!(d.represented_by_vague());
    // Adjacent bits must not trigger.
    d.operational_bitmap = 1 << 20;
    assert!(!d.represented_by_vague());
    d.operational_bitmap = 1 << 22;
    assert!(!d.represented_by_vague());
}

#[test]
fn vague_level_decodes_bits_22_23() {
    // Cookbook §2.4.2: vague_level at bits 22–23 (mask 0xC00000, shift 22).
    assert_eq!(DrawerFeatureFlags::VAGUE_LEVEL_MASK, 0xC00000);
    assert_eq!(DrawerFeatureFlags::VAGUE_LEVEL_SHIFT, 22);

    let mut d = sample();
    // Default: level 0.
    assert_eq!(d.vague_level(), 0);
    // Level 1: bit 22 set.
    d.operational_bitmap = 1 << 22;
    assert_eq!(d.vague_level(), 1);
    // Level 2: both bits 22 and 23 set.
    d.operational_bitmap = 3 << 22;
    assert_eq!(d.vague_level(), 2);
    // Level 0 again: clear.
    d.operational_bitmap = 0;
    assert_eq!(d.vague_level(), 0);
}

#[test]
fn vague_level_reserved_value_clamped_to_2() {
    // Value 0b11 (3) at bits 22–23 is reserved; must be clamped to 2.
    let mut d = sample();
    d.operational_bitmap = 3 << 22; // 0b11 = 3 = reserved, clamped to 2
    assert_eq!(d.vague_level(), 2);
}

#[test]
fn vague_tier_bits_independent() {
    // is_vague, represented_by_vague, and vague_level decode independently.
    let mut d = sample();
    d.operational_bitmap = DrawerFeatureFlags::IS_VAGUE
        | (1 << 22); // is_vague=1, vague_level=1, represented_by_vague=0
    assert!(d.is_vague());
    assert!(!d.represented_by_vague());
    assert_eq!(d.vague_level(), 1);

    d.operational_bitmap = DrawerFeatureFlags::REPRESENTED_BY_VAGUE;
    assert!(!d.is_vague());
    assert!(d.represented_by_vague());
    assert_eq!(d.vague_level(), 0);
}

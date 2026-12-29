// codechi:test zit
use super::sample;
use crate::drawer_operational::DrawerFeatureFlags;

#[test]
fn feature_flags_returns_masked_region() {
    let mut d = sample();
    d.operational_bitmap = DrawerFeatureFlags::HAS_VOICE | DrawerFeatureFlags::IS_PINNED;
    let flags = d.feature_flags();
    assert_eq!(
        flags & DrawerFeatureFlags::HAS_VOICE,
        DrawerFeatureFlags::HAS_VOICE
    );
    assert_eq!(
        flags & DrawerFeatureFlags::IS_PINNED,
        DrawerFeatureFlags::IS_PINNED
    );
    // Other regions are masked out.
    d.operational_bitmap = (1 << 30) | DrawerFeatureFlags::HAS_VOICE;
    assert_eq!(d.feature_flags(), DrawerFeatureFlags::HAS_VOICE);
}

#[test]
fn vault_class_is_bit_30_and_the_copy_accessor_carries_it() {
    let mut d = sample();
    assert!(!d.is_vault_class());
    // Bit 18 (reserved locked zone) is not the vault-class mark.
    d.operational_bitmap = DrawerFeatureFlags::IS_LOCKED_ZONE;
    assert!(!d.is_vault_class());
    d.operational_bitmap = DrawerFeatureFlags::IS_VAULT_CLASS
        | DrawerFeatureFlags::HAS_LINKS
        | DrawerFeatureFlags::SPAN_INDEXED
        | DrawerFeatureFlags::FACTS_EXTRACTED;
    assert!(d.is_vault_class());
    // The feature region alone drops bit 30; the copy accessor keeps it and
    // drops the derived bits 27-28.
    assert_eq!(d.feature_flags(), DrawerFeatureFlags::HAS_LINKS);
    assert_eq!(
        d.capture_feature_flags(),
        DrawerFeatureFlags::IS_VAULT_CLASS | DrawerFeatureFlags::HAS_LINKS
    );
}

// codechi:test zit
use super::sample;
use crate::drawer_operational::DrawerFeatureFlags;

#[test]
fn ever_accepted_is_bit_31_default_clear_and_isolated() {
    let mut d = sample();
    assert!(!d.was_ever_accepted());
    d.operational_bitmap = DrawerFeatureFlags::IS_VAULT_CLASS | DrawerFeatureFlags::EVER_ACCEPTED;
    assert!(d.was_ever_accepted() && d.is_vault_class());
    d.operational_bitmap &= !DrawerFeatureFlags::EVER_ACCEPTED;
    assert!(!d.was_ever_accepted() && d.is_vault_class());
    assert_eq!(DrawerFeatureFlags::EVER_ACCEPTED & i64::MIN, 0, "never the sign bit");
}

#[test]
fn has_current_representation_is_bit_19() {
    // Cookbook §2.4.1: has_current_representation at bit 19.
    let mut d = sample();
    assert!(!d.has_current_representation());
    d.operational_bitmap = 1 << 19;
    assert!(d.has_current_representation());
    // Adjacent bits must not trigger.
    d.operational_bitmap = 1 << 18;
    assert!(!d.has_current_representation());
    d.operational_bitmap = 1 << 20;
    assert!(!d.has_current_representation());
    // Composing with other feature flags: bit 19 must be detectable
    // regardless of what other feature bits are set.
    d.operational_bitmap = DrawerFeatureFlags::HAS_VOICE
        | DrawerFeatureFlags::IS_KEYSTONE
        | DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION;
    assert!(d.has_current_representation());
    // Clear it: representation removed.
    d.operational_bitmap &= !DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION;
    assert!(!d.has_current_representation());
}

#[test]
fn state_extension_flag_is_bit_24() {
    let mut d = sample();
    assert!(!d.state_extension_active());
    d.operational_bitmap = 1 << 24;
    assert!(d.state_extension_active());
    // Other bits don't trigger.
    d.operational_bitmap = 1 << 23;
    assert!(!d.state_extension_active());
}

#[test]
fn lineage_clustering_flag_is_bit_25() {
    let mut d = sample();
    assert!(!d.lineage_clustering_active());
    d.operational_bitmap = 1 << 25;
    assert!(d.lineage_clustering_active());
    // Other bits don't trigger.
    d.operational_bitmap = 1 << 24;
    assert!(!d.lineage_clustering_active());
}

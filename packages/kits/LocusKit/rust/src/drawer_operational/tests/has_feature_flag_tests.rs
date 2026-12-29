// codechi:test zit
use super::sample;
use crate::drawer_operational::DrawerFeatureFlags;

#[test]
fn has_feature_flag_single_bit() {
    let mut d = sample();
    d.operational_bitmap = DrawerFeatureFlags::HAS_IMAGE;
    assert!(d.has_feature_flag(DrawerFeatureFlags::HAS_IMAGE));
    assert!(!d.has_feature_flag(DrawerFeatureFlags::HAS_VOICE));
}

#[test]
fn has_feature_flag_composed() {
    // Composed mask: caller asks "all of HAS_VOICE AND HAS_IMAGE set?"
    let mut d = sample();
    d.operational_bitmap = DrawerFeatureFlags::HAS_VOICE | DrawerFeatureFlags::HAS_IMAGE;
    let composed = DrawerFeatureFlags::HAS_VOICE | DrawerFeatureFlags::HAS_IMAGE;
    assert!(d.has_feature_flag(composed));

    d.operational_bitmap = DrawerFeatureFlags::HAS_VOICE; // missing HAS_IMAGE
    assert!(!d.has_feature_flag(composed));
}

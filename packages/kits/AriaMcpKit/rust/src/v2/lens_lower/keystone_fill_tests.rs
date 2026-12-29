// codechi:test rit
use locus_kit::{drawer::Drawer, drawer_operational::DrawerFeatureFlags};
use super::keystone_fill::keystone_fill;

#[test]
fn keystone_flag_is_read_from_the_operational_bitmap() {
    let mut drawer = Drawer::new("id", "body", "room", "caller", 0, "model");
    drawer.operational_bitmap = 0;
    assert!(!keystone_fill(&drawer).1);
    drawer.operational_bitmap = DrawerFeatureFlags::IS_KEYSTONE;
    assert!(keystone_fill(&drawer).1);
}

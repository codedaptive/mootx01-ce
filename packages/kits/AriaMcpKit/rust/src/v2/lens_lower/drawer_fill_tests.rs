// codechi:test rit
use locus_kit::drawer::Drawer;
use super::{drawer_fill::drawer_fill, DrawerFill};

#[test]
fn restricted_provenance_does_not_expose_content() {
    let mut drawer = Drawer::new("id", "private body", "room", "caller", 0, "model");
    drawer.subject = Some("private subject".into());
    drawer.provenance = 32_i64 << 30;
    assert!(matches!(drawer_fill(&drawer), DrawerFill::Restricted));
}

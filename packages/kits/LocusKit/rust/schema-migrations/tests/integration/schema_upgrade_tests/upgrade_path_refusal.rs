// codechi:test zit

use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};

#[test]
fn upgrade_path_refuses_every_version_but_fresh_floor_and_current() {
    assert_eq!(upgrade_path(0), SchemaUpgradePath::Fresh);
    assert_eq!(upgrade_path(10), SchemaUpgradePath::Upgrade { from: 10 });
    assert_eq!(upgrade_path(19), SchemaUpgradePath::Upgrade { from: 19 });
    assert_eq!(upgrade_path(20), SchemaUpgradePath::Upgrade { from: 20 });
    assert_eq!(upgrade_path(21), SchemaUpgradePath::Upgrade { from: 21 });
    assert_eq!(upgrade_path(22), SchemaUpgradePath::Upgrade { from: 22 });
    assert_eq!(upgrade_path(23), SchemaUpgradePath::Upgrade { from: 23 });
    assert_eq!(upgrade_path(24), SchemaUpgradePath::Upgrade { from: 24 });
    assert_eq!(upgrade_path(25), SchemaUpgradePath::Current);
    for found in [1, 9, 11, 12, 13, 14, 15, 16, 17, 18, 26] {
        assert_eq!(upgrade_path(found), SchemaUpgradePath::Unsupported { found });
    }
}

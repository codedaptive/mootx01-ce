// codechi:test zut
use super::MonitoringMigrationArm;

#[test]
fn select_maps_each_control_row_pair_to_its_arm() {
    let rows: [(Option<&str>, Option<&str>, Option<MonitoringMigrationArm>); 8] = [
        (Some("0"), Some("default"), Some(MonitoringMigrationArm::FlipOn)),
        (Some("0"), None, Some(MonitoringMigrationArm::MarkUnknown)),
        (Some("1"), None, Some(MonitoringMigrationArm::MarkDefault)),
        (None, None, Some(MonitoringMigrationArm::MarkDefault)),
        (Some("0"), Some("user"), None),
        (Some("0"), Some("unknown"), None),
        (Some("1"), Some("default"), None),
        (Some("1"), Some("user"), None),
    ];
    for (monitoring, source, expected) in rows {
        assert_eq!(
            MonitoringMigrationArm::select(monitoring, source),
            expected,
            "monitoring {monitoring:?}, source {source:?}"
        );
    }
}

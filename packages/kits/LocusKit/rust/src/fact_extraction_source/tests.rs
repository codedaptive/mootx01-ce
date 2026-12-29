// codechi:test zit
use super::*;

/// Every raw state value, live and tombstoned: a live drawer is a source
/// exactly when its raw is currently believed (0-3) or superseded (16).
/// Undeclared raws, including 4-15, are not sources.
#[test]
fn source_rule_is_live_and_active_cluster_or_superseded() {
    for raw in 0..64i64 {
        let mut drawer = Drawer::new("d", "c", "p", "a", 0, "m");
        drawer.adjective_bitmap = raw;
        assert_eq!(drawer.is_fact_extraction_source(), matches!(raw, 0..=3 | 16), "raw {raw}");
        drawer.tombstoned_at = Some(1);
        assert!(!drawer.is_fact_extraction_source(), "tombstoned raw {raw}");
    }
}

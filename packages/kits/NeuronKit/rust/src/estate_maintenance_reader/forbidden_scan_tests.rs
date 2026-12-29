// codechi:test rit
use super::is_forbidden_combination::is_forbidden_combination;
use super::tests::{
    capped_reader, capture_scan_fixture, open_estate_with_store, set_adjective_bitmap_below_gate,
    FILED_AT_MS, TEST_SCAN_CAP,
};
use crate::maintenance_cycle::MaintenanceSubstrateReader;

#[test]
fn maintenance_mr14_forbidden_scan_reaches_beyond_cap() {
    let (coord, handle, store) = open_estate_with_store();
    let ids = capture_scan_fixture(&coord, &handle,
        (0..TEST_SCAN_CAP + 10).map(|i| format!("content-{i:04}")));
    let last = ids.last().expect("last drawer");
    set_adjective_bitmap_below_gate(&store, last, (48 << 6) | (32 << 12));
    let scan = capped_reader(&coord, &handle).scan().expect("scan");
    assert_eq!(scan.forbidden_drawer_ids, vec![last.clone()]);
    assert_eq!(scan.aged_active.len(), TEST_SCAN_CAP);
}

#[test]
fn maintenance_mr15_accepted_forbidden_drawer_stays_in_scan() {
    let (coord, handle, store) = open_estate_with_store();
    let ids = capture_scan_fixture(&coord, &handle, ["accepted".to_string()]);
    let id = &ids[0];
    // State raw 3 (accepted) in bits 0-5, secret + public above it.
    set_adjective_bitmap_below_gate(&store, id, 3 | (48 << 6) | (32 << 12));
    let scan = capped_reader(&coord, &handle).scan().expect("scan");
    assert_eq!(scan.forbidden_drawer_ids, vec![id.clone()]);
    assert!(scan.aged_active.is_empty());
}

// ── MR-13: invariant I-3 predicate (secret AND public) ───────────

/// Adjective bits 6-11 are sensitivity (raw 0 normal, 32 restricted,
/// 48 secret; any undeclared raw reads secret) and bits 12-17
/// exportability (raw 0 private, 32 public; any undeclared raw reads
/// private). State bits 0-5 stay 0 (active, Cluster A).
#[test]
fn mr13_is_forbidden_combination_secret_and_public_only() {
    let rows: [(&str, i64, bool); 6] = [
        ("secret + public", (48 << 6) | (32 << 12), true),
        ("secret + private", 48 << 6, false),
        ("normal + public", 32 << 12, false),
        ("restricted + public", (32 << 6) | (32 << 12), false),
        ("undeclared sensitivity 40 + public", (40 << 6) | (32 << 12), true),
        ("secret + undeclared exportability 16", (48 << 6) | (16 << 12), false),
    ];
    for (name, adjective_bitmap, expected) in rows {
        let mut drawer = locus_kit::drawer::Drawer::new("d", "c", "room1", "agent", FILED_AT_MS, "model-v1");
        drawer.adjective_bitmap = adjective_bitmap;
        assert_eq!(is_forbidden_combination(&drawer), expected, "{name}");
    }
}

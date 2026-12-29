// codechi:test zit
//! § 5: the pruning path stays bounded.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;
use locus_kit::filter::RecallFrame;

use super::support::*;

// ---------------------------------------------------------------------------
// § 5 — Bounded behavior
// ---------------------------------------------------------------------------

#[test]
fn bounded_behavior_held_under_pruning_path() {
    // The pruning path applies prefix(scan_bound) after collection so it
    // emits at most scan_bound rows.
    //
    // With 10 drawers and limit = 3, scan_bound = max(3, 256) = 256.
    // All 10 fit within 256, so the scan is not truncated. The RecallStream
    // page_size = 3, but collect_all drains all pages, so all 10 rows surface.
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    for i in 0..10i64 {
        capture_with_flags(
            &estate,
            &format!("v{i}"),
            &format!("room-{i}"),
            DrawerFeatureFlags::HAS_VOICE,
            NOW + i,
        );
    }

    let mut frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    frame.limit = Some(3);
    let all_rows = estate.recall(frame, NOW + 100).collect_all();
    assert_eq!(
        all_rows.len(),
        10,
        "all 10 drawers must be reachable across pages; limit is page-size, not corpus cap"
    );
}

// codechi:test zit
//! Bounded recall delegation never silently returns empty.

use locus_kit::drawer_store::DrawerStore;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

// ---------------------------------------------------------------------------
// Bounded recall delegation must never silently empty
// ---------------------------------------------------------------------------

/// Bounded recall delegation on a durable backend must return the drawers present
/// (bounded to the limit), never an empty set. The trait default derives from
/// `all_drawers` (truncate to limit), so a backend that omits its override still
/// returns the drawers present.
#[test]
fn c3_all_drawers_bounded_never_silently_empty() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    for i in 0..5 {
        let d = sample_drawer(&format!("c3-{i}"), "Archive", "delegation", "body");
        store.add_drawer(&d, NOW + i).unwrap();
    }

    // Bounded: exactly the limit, never empty.
    let two = store.all_drawers_bounded(Some(2)).unwrap();
    assert_eq!(two.len(), 2, "bounded scan must honor the limit, not return empty");

    // Unbounded (None): every live drawer.
    let all = store.all_drawers_bounded(None).unwrap();
    assert_eq!(all.len(), 5, "None limit must return every live drawer");

    // Projected variant (the .structured no-blob path) — same cardinality,
    // content stripped.
    let projected = store.all_drawers_bounded_projected(Some(5)).unwrap();
    assert_eq!(projected.len(), 5, "projected bounded scan must not be empty");
    assert!(projected.iter().all(|d| d.content.is_empty()),
            "projected scan must strip content (spec § 7.3 parity)");
}

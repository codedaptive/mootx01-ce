// codechi:test zit
//! The bounded DESC reads stay bounded through `Arc<dyn DrawerStore>`.

use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// Bounded scan stays bounded via Arc<dyn DrawerStore>
//
// Guards the DESC forwarding overrides on the wrapper types. Without the
// forwards, trait-object dispatch hits the O(estate) default (load
// all_drawers, reverse, truncate) even when the concrete backend has an
// efficient (eventTime DESC, content DESC, id DESC, LIMIT) implementation.
// These tests assert that bounded DESC methods called through
// Arc<dyn DrawerStore> on an estate larger than the limit return at most
// `limit` rows. The default returns the same rows, only slower, so the row
// count is the observable check.
// ---------------------------------------------------------------------------

/// `all_drawers_bounded_desc` via `Arc<dyn DrawerStore>` must return at
/// most `limit` rows even when the estate has more rows than the limit.
/// If the forwarding override is absent, the O(estate) default materialises
/// all rows and truncates. The result is the same either way, so this test
/// checks the row bound, not the efficiency.
#[test]
fn arc_dyn_drawer_store_bounded_desc_respects_limit() {
    let db = TempDb::new();
    // Wrap the store in Arc<dyn DrawerStore> — this is the production usage
    // path (AriaMcpKit's estate_registry.rs new_sqlite). If SqliteDrawerStore.all_drawers_bounded_desc
    // is absent, Arc dispatch falls through to the O(estate) trait default.
    let store: Arc<dyn DrawerStore> = Arc::new(open_sqlite(db.path()));

    let limit: usize = 3;
    // Insert `limit + 3` drawers so a non-bounded scan would return more.
    for i in 0..(limit + 3) {
        let id = tid(&format!("arc-bounded-{}", i));
        // Distinct filed_at (Drawer::new sets eventTime equal to it) so the
        // order is deterministic without a tie-break.
        let filed_at = NOW + i as i64;
        let mut d = Drawer::new(id.as_str(), "content", &tid("node-w-r"), "alice", filed_at, "test-v1");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, filed_at).unwrap();
    }

    let result = store
        .all_drawers_bounded_desc(Some(limit))
        .expect("arc bounded_desc must succeed");

    assert_eq!(
        result.len(),
        limit,
        "bounded_desc via Arc<dyn DrawerStore> must return exactly {limit} rows (got {}); \
        if the forwarding override is absent the default path materialises all rows first",
        result.len()
    );
    // Verify newest-first order: the scan is eventTime DESC, and eventTime
    // equals filed_at here, so the highest filed_at comes first.
    let filed_ats: Vec<i64> = result.iter().map(|d| d.filed_at).collect();
    let mut sorted_desc = filed_ats.clone();
    sorted_desc.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(
        filed_ats, sorted_desc,
        "bounded_desc via Arc<dyn DrawerStore> must be sorted newest-first; got filed_ats={:?}",
        filed_ats
    );
}

/// `all_drawers_bounded_projected_desc` via `Arc<dyn DrawerStore>` must
/// return at most `limit` rows and omit content blobs (content == "").
/// Guards that the projected DESC forward is also present on the wrapper.
#[test]
fn arc_dyn_drawer_store_bounded_projected_desc_respects_limit() {
    let db = TempDb::new();
    let store: Arc<dyn DrawerStore> = Arc::new(open_sqlite(db.path()));

    let limit: usize = 2;
    for i in 0..(limit + 4) {
        let id = tid(&format!("arc-proj-{}", i));
        let filed_at = NOW + i as i64;
        let mut d = Drawer::new(id.as_str(), "some-content", &tid("node-w-r"), "alice", filed_at, "test-v1");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, filed_at).unwrap();
    }

    let result = store
        .all_drawers_bounded_projected_desc(Some(limit))
        .expect("arc bounded_projected_desc must succeed");

    assert_eq!(
        result.len(),
        limit,
        "bounded_projected_desc via Arc<dyn DrawerStore> must return exactly {limit} rows (got {})",
        result.len()
    );
    // Projected (structured) scan must clear content blobs.
    for d in &result {
        assert!(
            d.content.is_empty(),
            "projected desc scan must return empty content; got {:?}",
            d.content
        );
    }
}

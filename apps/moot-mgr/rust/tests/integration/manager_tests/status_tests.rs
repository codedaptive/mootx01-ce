use std::collections::BTreeMap;

use super::support::{started_manager, NOW};

// ───────────────────────────── status surface ──────────────────────────────

#[test]
fn status_groups_by_dropbox_and_estate() {
    let mut m = started_manager();
    {
        let store = m.stats_store().unwrap();
        store.insert_metric("server.rss_mb", 12.0, &BTreeMap::new(), NOW, "dropbox-a").unwrap();
        store.insert_event("capture", 0, "r1", "estate-a", NOW, "dropbox-a").unwrap();
        store.insert_event("think", 1, "r2", "estate-b", NOW, "dropbox-b").unwrap();
    }
    let report = m.status(NOW, 20).unwrap();
    assert_eq!(report.total_events, 2);
    // By-dropbox: dropbox-a has 1 metric + 1 event; dropbox-b has 1 event.
    assert_eq!(report.by_dropbox.len(), 2);
    // By-estate: estate-a and estate-b each have 1 event.
    assert_eq!(report.by_estate.len(), 2);
    // renderText is deterministic and human-readable.
    let text = report.render_text();
    assert!(text.contains("moot-mgr status"));
    assert!(text.contains("by dropbox:"));
    assert!(text.contains("by estate:"));
    m.stop();
}

use std::collections::BTreeMap;

use crate::common;

use super::support::{started_manager, started_manager_with_daemon_base, NOW};

// ───────────────────────────── read-API payloads ───────────────────────────

#[test]
fn server_payload_reports_totals_and_dropboxes() {
    let mut m = started_manager();
    m.set_monitoring(true).unwrap();
    {
        let store = m.stats_store().unwrap();
        store.insert_metric("server.rss_mb", 42.0, &BTreeMap::new(), NOW, "dropbox-a").unwrap();
        store.insert_event("capture", 0, "r1", "estate-a", NOW, "dropbox-a").unwrap();
    }
    let p = m.server_payload(NOW, 123).unwrap();
    assert!(p.monitoring_enabled);
    assert_eq!(p.uptime_seconds, 123);
    assert_eq!(p.estate_count, 1);
    assert_eq!(p.total_events, 1);
    assert_eq!(p.total_metrics, 1);
    // The latest server.rss_mb sample is surfaced.
    assert_eq!(p.rss_mb, Some(42.0));
    assert!(p.by_dropbox.iter().any(|d| d.name == "dropbox-a"));
    m.stop();
}

#[test]
fn estates_payload_rolls_up_events_per_estate() {
    // The daemon base is a closed port, so the admin proxy degrades to None.
    let mut m = started_manager_with_daemon_base(Some(common::closed_loopback_daemon_base()));
    {
        let store = m.stats_store().unwrap();
        store.insert_event("capture", 0, "r1", "estate-a", NOW - 5.0, "dropbox-a").unwrap();
        store.insert_event("capture", 0, "r2", "estate-a", NOW, "dropbox-a").unwrap();
        store.insert_event("capture", 0, "r3", "estate-b", NOW, "dropbox-a").unwrap();
    }
    let p = m.estates_payload().unwrap();
    let a = p.estates.iter().find(|e| e.id == "estate-a").unwrap();
    assert_eq!(a.event_count, 2);
    assert!(a.last_event_ts.is_some());
    // The closed daemon base makes the admin proxy fail, so the payload carries
    // no daemon section. Daemon admin rows are covered by proxy_admin_estates_parse_valid_daemon_response in daemon_proxy_tests.rs.
    assert!(p.admin.is_none(), "closed daemon base must leave admin unset");
    m.stop();
}

#[test]
fn events_payload_is_newest_first() {
    let mut m = started_manager();
    {
        let store = m.stats_store().unwrap();
        store.insert_event("capture", 0, "old", "e", NOW - 100.0, "d").unwrap();
        store.insert_event("capture", 0, "new", "e", NOW, "d").unwrap();
    }
    let p = m.events_payload(100).unwrap();
    assert_eq!(p.events.len(), 2);
    // Newest first: the NOW event leads.
    assert_eq!(p.events[0].drawer_id.as_deref(), Some("new"));
    m.stop();
}

#[test]
fn config_payload_reflects_monitoring_and_retention() {
    let mut m = started_manager();
    m.set_monitoring(true).unwrap();
    m.set_retention(3600).unwrap();
    let p = m.config_payload().unwrap();
    assert!(p.monitoring_enabled);
    assert_eq!(p.retention_seconds, 3600);
    // No retention pass run yet → epoch-zero sentinel.
    assert_eq!(p.retention_cutoff, "1970-01-01T00:00:00.000Z");
    m.stop();
}

#[test]
fn graph_payload_is_pending_without_snapshot() {
    let mut m = started_manager();
    let p = m.graph_payload(NOW, None).unwrap();
    assert!(p.structure_pending);
    // Compact format: parallel ids array is empty when no snapshot is available.
    assert!(p.ids.is_empty());
    assert_eq!(p.estate, "all");
    assert!(!p.pending.is_empty());
    // The local-fallback path always emits codes/codeIndex as empty
    // arrays — never omitted, never null.
    assert!(p.codes.is_empty());
    assert!(p.code_index.is_empty());
    m.stop();
}

#[test]
fn graph_payload_serves_stored_snapshot() {
    let mut m = started_manager();
    {
        let store = m.stats_store().unwrap();
        // A minimal stored snapshot the governor would write.
        let snapshot = r#"{"nodes":[{"id":"n1","nounType":0,"communityId":0,"centrality":0.5,"anomaly":false}],"edges":[],"structurePending":false,"generatedTs":"2023-11-14T22:13:20.000Z"}"#;
        store.write_topology_snapshot("estate-a", NOW, snapshot, None).unwrap();
    }
    let p = m.graph_payload(NOW, Some("estate-a")).unwrap();
    assert!(!p.structure_pending);
    // Compact format: verify node appeared in the parallel ids array.
    assert_eq!(p.ids.len(), 1);
    assert_eq!(p.ids[0], "n1");
    assert_eq!(p.estate, "estate-a");
    // This fixture predates udcCode — decode tolerates the absent
    // key and the node gets the -1 "no code" sentinel.
    assert_eq!(p.code_index, vec![-1]);
    assert!(p.codes.is_empty());
    assert!(p.position_q16.is_empty(), "legacy snapshots must retain layout fallback");
    m.stop();
}

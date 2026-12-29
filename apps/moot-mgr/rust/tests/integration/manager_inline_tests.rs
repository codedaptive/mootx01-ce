// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// manager_inline_tests.rs — manager tests on a started manager's real stats store, through
// the public API only: the community-count cap and the classification-code dictionary of
// `graph_payload`, its local-fallback codes, and the owner-only store directory.
//
// The payload tests that need the crate-private FDC stand-in (`FakeFdc`, `FdcFacts`) and
// the daemon stub stay in src/manager/tests.rs (`manager::tests`).

use moot_mgr::manager::MootManager;
use moot_mgr::manager_config::ManagerConfig;

/// Build a started manager backed by a unique temp directory.
fn temp_manager() -> MootManager {
    let dir = std::env::temp_dir().join(format!("moot-mgr-rust-test-{}", uuid_hex()));
    std::fs::create_dir_all(&dir).unwrap();
    let store_path = dir.join("stats.sqlite").to_string_lossy().to_string();
    let mut mgr = MootManager::new(ManagerConfig::new(
        store_path,
        moot_mgr::manager_config::DEFAULT_RETENTION_WINDOW_SECS,
        moot_mgr::manager_config::DEFAULT_RETENTION_CADENCE_SECS,
    ));
    mgr.start().expect("manager start must succeed in tests");
    mgr
}

/// Test temp-path ID (no rand dep). Not deterministic: it mixes the subsecond clock with a stack address.
fn uuid_hex() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    format!("{:08x}-{:p}", nanos, &nanos as *const _)
}

// ── community count cap — unbounded allocation guard ─────────────────────

#[test]
fn graph_payload_community_count_capped_at_10000() {
    // A crafted metric carrying a value far above any sane community count
    // must be clamped to 10,000 so graph_payload() cannot allocate an
    // unbounded Vec in response to a crafted sample.
    let mgr = temp_manager();
    let store = mgr.stats_store().unwrap();
    // Insert a metric with a value of 999_999 — simulates a crafted sample.
    let mut tags = std::collections::BTreeMap::new();
    tags.insert("estate".to_string(), "home".to_string());
    tags.insert("node_count".to_string(), "12".to_string());
    tags.insert("community_count".to_string(), "999999".to_string());
    store
        .insert_metric("community.assignment", 999_999.0, &tags, 100.0, "substrateml")
        .expect("insert must succeed");
    // graph_payload() derives dropboxIDs from events, so the matching event below
    // puts "substrateml" in viz_dropbox_ids and the metric row above is found.
    store
        .insert_event("write", 1, "node-0", "home", 100.0, "substrateml")
        .expect("insert event must succeed");
    let payload = mgr.graph_payload(100.0, None).expect("graph_payload must succeed");
    // The cap is 10,000 — the Vec must never exceed that regardless of the
    // stored value.
    assert!(
        payload.communities.len() <= 10_000,
        "community count must be capped at 10,000; got {}",
        payload.communities.len()
    );
    assert_eq!(payload.communities.len(), 10_000, "cap is exactly 10,000");
}

// ── per-node classification codes — dictionary encoding ──────────

#[test]
fn graph_payload_codes_dedupe_in_first_seen_order() {
    // Four nodes: n1="657", n2="615.85", n3="657" (repeat — must reuse
    // n1's dictionary slot, not append a duplicate), n4 has no udcCode
    // key at all (absent — tolerant decode, sentinel -1).
    let mgr = temp_manager();
    let store = mgr.stats_store().unwrap();
    let snapshot = r#"{"nodes":[
        {"id":"n1","communityId":0,"centrality":0.1,"anomaly":false,"udcCode":"657"},
        {"id":"n2","communityId":0,"centrality":0.2,"anomaly":false,"udcCode":"615.85"},
        {"id":"n3","communityId":0,"centrality":0.3,"anomaly":false,"udcCode":"657"},
        {"id":"n4","communityId":0,"centrality":0.4,"anomaly":false}
    ],"edges":[],"structurePending":false}"#;
    store.write_topology_snapshot("estate-codes", 100.0, snapshot, None).unwrap();
    let payload = mgr.graph_payload(100.0, Some("estate-codes")).expect("graph_payload must succeed");

    // Dictionary is deduped, first-seen order: "657" (n1) before "615.85" (n2).
    assert_eq!(payload.codes, vec!["657".to_string(), "615.85".to_string()]);
    // codeIndex is parallel to ids: n1→0, n2→1, n3→0 (reused slot), n4→-1 (absent).
    assert_eq!(payload.ids, vec!["n1", "n2", "n3", "n4"]);
    assert_eq!(payload.code_index, vec![0, 1, 0, -1]);
}

#[test]
fn graph_payload_empty_udc_code_is_sentinel_not_dictionary_entry() {
    // An explicit empty-string udcCode is treated identically to an
    // absent key — never a "" entry in the dictionary.
    let mgr = temp_manager();
    let store = mgr.stats_store().unwrap();
    let snapshot = r#"{"nodes":[
        {"id":"n1","communityId":0,"centrality":0.1,"anomaly":false,"udcCode":""},
        {"id":"n2","communityId":0,"centrality":0.2,"anomaly":false,"udcCode":"540"}
    ],"edges":[],"structurePending":false}"#;
    store.write_topology_snapshot("estate-empty-code", 100.0, snapshot, None).unwrap();
    let payload = mgr.graph_payload(100.0, Some("estate-empty-code")).expect("graph_payload must succeed");

    assert_eq!(payload.codes, vec!["540".to_string()]);
    assert_eq!(payload.code_index, vec![-1, 0]);
}

#[test]
fn graph_payload_tolerates_snapshot_predating_udc_code() {
    // A snapshot written before udcCode existed — no node carries a udcCode key
    // anywhere. Decode must not error; every node gets the -1 sentinel
    // and the dictionary stays empty.
    let mgr = temp_manager();
    let store = mgr.stats_store().unwrap();
    let snapshot = r#"{"nodes":[
        {"id":"n1","communityId":0,"centrality":0.1,"anomaly":false},
        {"id":"n2","communityId":1,"centrality":0.2,"anomaly":false}
    ],"edges":[],"structurePending":false}"#;
    store.write_topology_snapshot("estate-old", 100.0, snapshot, None).unwrap();
    let payload = mgr.graph_payload(100.0, Some("estate-old")).expect("graph_payload must succeed");

    assert!(payload.codes.is_empty(), "no udcCode anywhere → empty dictionary");
    assert_eq!(payload.code_index, vec![-1, -1]);
}

#[test]
fn graph_payload_fallback_codes_are_empty_not_null() {
    // No snapshot written yet (structurePending path) — codes/codeIndex
    // must be present as empty arrays, never omitted or null.
    let mgr = temp_manager();
    let payload = mgr.graph_payload(100.0, None).expect("graph_payload must succeed");
    assert!(payload.structure_pending);
    assert!(payload.codes.is_empty());
    assert!(payload.code_index.is_empty());
    // Confirm the wire actually emits the keys (not an omitted Option).
    let json = serde_json::to_string(&payload).expect("serialise must succeed");
    assert!(json.contains("\"codes\":[]"));
    assert!(json.contains("\"codeIndex\":[]"));
}

// ── store directory permissions — owner-only (0700) ──────────────────────

#[cfg(unix)]
#[test]
fn start_creates_store_dir_with_0700_permissions() {
    // The stats store directory must not be world- or group-readable.
    // SQLite WAL/SHM files land here and must stay private to the owning user.
    use std::os::unix::fs::MetadataExt;
    let dir = std::env::temp_dir().join(format!("moot-perms-{}", uuid_hex()));
    let store_path = dir.join("stats.sqlite").to_string_lossy().to_string();
    let mut mgr = MootManager::new(ManagerConfig::new(
        store_path,
        moot_mgr::manager_config::DEFAULT_RETENTION_WINDOW_SECS,
        moot_mgr::manager_config::DEFAULT_RETENTION_CADENCE_SECS,
    ));
    mgr.start().expect("manager start must succeed");
    let meta = std::fs::metadata(&dir).expect("dir must exist after start");
    let mode = meta.mode() & 0o777;
    assert_eq!(mode, 0o700, "store dir must be 0700; got {:o}", mode);
}

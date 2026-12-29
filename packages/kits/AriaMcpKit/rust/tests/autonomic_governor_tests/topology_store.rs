// codechi:test rit
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::governor_topology_sink::GovernorTopologySink;
use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::governor_topology_adapter::StatsStoreTopologySink;

use crate::hermetic_pool::hermetic_pool_paths;

/// The topology snapshot key for an estate: the uppercase hyphenated id, which is what the
/// governor writes and what Swift's `uuidString` renders (NeuronKit S-57, S-68).
/// `Uuid::to_string` alone is lowercase.
fn topology_snapshot_key(estate_uuid: [u8; 16]) -> String {
    uuid::Uuid::from_bytes(estate_uuid).to_string().to_uppercase()
}

/// AG-13: When a stats store is provided, topology snapshot duty writes a
/// valid JSON payload to `topology_snapshots` with `structurePending: true`.
#[test]
fn ag13_topology_snapshot_duty_writes_to_store() {
    use observer_sink::StatsStore;

    // Open an in-memory stats store (SQLite in-memory via persistence-kit).
    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");

    let stats_store_arc = Arc::new(store);
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let estate_id = topology_snapshot_key(handle.estate_uuid);

    // cadence=0 so the snapshot fires immediately on every tick.
    let sink: Box<dyn GovernorTopologySink> =
        Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        0,
        Some(sink),
        0,
        pool_dir,
        artifact,
    );

    // The duty is gated on the LIVE monitoring flag — enable it first
    // (fresh stores default off, and off must be free).
    stats_store_arc.set_monitoring_enabled(true).expect("enable monitoring");

    // First tick fires topology snapshot duty and writes to the store.
    let t0 = UNIX_EPOCH + Duration::from_secs(10_000_000);
    let report = governor.tick(t0);
    assert!(report.topology_snapshot_fired, "first tick must fire topology snapshot");

    // Read back the snapshot: the analysis comes from neuron-kit graph_topology;
    // structurePending is false even on an empty estate, and arrays are empty.
    let payload_bytes = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("latest_topology_snapshot must succeed")
        .expect("snapshot must be present after tick");

    let value: serde_json::Value =
        serde_json::from_str(&payload_bytes).expect("payload must be valid JSON");
    assert_eq!(
        value["structurePending"], serde_json::Value::Bool(false),
        "Rust topology snapshot carries real analysis (structurePending:false)"
    );
    assert!(value["nodes"].is_array());
    assert!(value["communities"].is_array());
    assert!(
        value["generatedTs"].is_string(),
        "payload must carry a generatedTs string; got {:?}", value["generatedTs"]
    );
}

/// AG-14: monitoring OFF gates the topology duty — no snapshot is written
/// even at a due cadence ("off is free").
#[test]
fn ag14_monitoring_off_gates_topology_duty() {
    use observer_sink::StatsStore;

    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");
    let stats_store_arc = Arc::new(store);

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let estate_id = topology_snapshot_key(handle.estate_uuid);

    let sink: Box<dyn GovernorTopologySink> =
        Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 0, Some(sink), 0, pool_dir, artifact);

    // Fresh stores default ON. Exercise the operator-off state explicitly:
    // the duty must not write.
    stats_store_arc.set_monitoring_enabled(false).expect("disable monitoring");
    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(11_000_000));
    let absent = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error");
    assert!(absent.is_none(), "monitoring off must skip the snapshot write");

    // Flip on: the next due cadence computes without a restart.
    stats_store_arc.set_monitoring_enabled(true).expect("enable monitoring");
    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(11_000_300));
    let present = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error");
    assert!(present.is_some(), "monitoring on must resume the snapshot write");
}

/// AG-15: the inputs dirty token skips recomputation on an unchanged estate —
/// the stored generated_at does not advance across a second due cadence.
#[test]
fn ag15_unchanged_estate_skips_recompute() {
    use observer_sink::StatsStore;

    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");
    let stats_store_arc = Arc::new(store);
    stats_store_arc.set_monitoring_enabled(true).expect("enable monitoring");

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let estate_id = topology_snapshot_key(handle.estate_uuid);

    let sink: Box<dyn GovernorTopologySink> =
        Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 0, Some(sink), 0, pool_dir, artifact);

    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(12_000_000));
    let first = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error")
        .expect("first snapshot present");

    // Second due cadence, estate unchanged: the duty yields an identical dirty
    // token and skips — the stored payload (including generatedTs) is untouched.
    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(12_000_600));
    let second = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error")
        .expect("snapshot still present");

    assert_eq!(first, second,
               "unchanged estate must not rewrite the snapshot (generatedTs preserved)");
}

/// AG-15b: the stable fingerprint IS persisted (in its own column, so a
/// restarting governor can skip the recompute), but it must NOT leak into the
/// served topology JSON payload, which moot-mgr renders verbatim. Two things:
///   1. The fingerprint is persisted and loadable (`load_topology_fingerprint`).
///   2. The served payload is the topology wire shape only — no token fields.
#[test]
fn ag15b_fingerprint_persisted_but_excluded_from_payload() {
    use observer_sink::StatsStore;

    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");
    let stats_store_arc = Arc::new(store);
    stats_store_arc.set_monitoring_enabled(true).expect("enable monitoring");

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let estate_id = topology_snapshot_key(handle.estate_uuid);

    let sink: Box<dyn GovernorTopologySink> =
        Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 0, Some(sink), 0, pool_dir, artifact);

    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(15_000_000));
    let payload = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error")
        .expect("snapshot present");

    // (1) The fingerprint is persisted for the post-restart skip.
    let fingerprint = stats_store_arc
        .load_topology_fingerprint(&estate_id)
        .expect("load must not error")
        .expect("a fingerprint must be persisted alongside the snapshot");
    assert!(!fingerprint.is_empty(), "persisted fingerprint must be non-empty");

    // (2) The served payload is the topology wire shape only — no token fields,
    // and the fingerprint travels as a separate column, not embedded in the JSON.
    assert!(!payload.contains("inputs_digest"),
            "token field name (rust) must not appear in served payload");
    assert!(!payload.contains("inputsDigest"),
            "token field name (swift wire) must not appear in served payload");
    assert!(!payload.contains(&fingerprint),
            "fingerprint must travel as a separate column, not embedded in the payload JSON");
    // What SHOULD be there: the topology snapshot wire shape.
    assert!(payload.contains("structurePending"),
            "served payload must be the topology snapshot");
}

/// AG-15c: a FRESH governor (simulating a process restart) loads the
/// persisted fingerprint on its first duty and skips the recompute when the
/// estate is unchanged. Proves the persist→load→skip chain holds across the
/// governor's in-memory state boundary, not just within one governor instance.
#[test]
fn ag15c_restart_loads_fingerprint_and_skips_recompute() {
    use observer_sink::StatsStore;

    // One shared store across both governor "lifetimes".
    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");
    let stats_store_arc = Arc::new(store);
    stats_store_arc.set_monitoring_enabled(true).expect("enable monitoring");

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let estate_id = topology_snapshot_key(handle.estate_uuid);

    // First "process": governor writes a snapshot + persists the fingerprint.
    {
        let sink: Box<dyn GovernorTopologySink> =
            Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
        let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
        let mut governor = AutonomicGovernor::new_for_testing_with_pool(
            Arc::clone(&coord), handle, 0, Some(sink), 0, pool_dir, artifact);
        let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(16_000_000));
    }
    let first = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error")
        .expect("first snapshot present");

    // Second "process": a brand-new governor (no in-memory fingerprint) opens on
    // the same store + unchanged estate. Its first duty loads the persisted
    // fingerprint, finds it matches, and skips the write — generatedTs unchanged.
    {
        let sink: Box<dyn GovernorTopologySink> =
            Box::new(StatsStoreTopologySink::new(Arc::clone(&stats_store_arc)));
        let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
        let mut governor = AutonomicGovernor::new_for_testing_with_pool(
            coord, handle, 0, Some(sink), 0, pool_dir, artifact);
        let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(16_000_600));
    }
    let second = stats_store_arc
        .latest_topology_snapshot(Some(&estate_id))
        .expect("read must not error")
        .expect("snapshot still present");

    assert_eq!(first, second,
               "restart with unchanged estate must skip recompute (loaded fingerprint matched)");
}

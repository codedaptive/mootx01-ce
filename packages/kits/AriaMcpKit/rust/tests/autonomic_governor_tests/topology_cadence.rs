// codechi:test rit
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_pool::hermetic_pool_paths;

// MARK: - §6 Topology snapshot

/// AG-11: Topology snapshot fires on first tick (cadence = 0 → always fires).
#[test]
fn ag11_topology_snapshot_fired_on_first_tick() {
    // new_for_testing passes cadence_ms=0 directly — avoids env-var
    // pollution across parallel test threads.
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 0, None, 0, pool_dir, artifact);

    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(8_000_000));
    assert!(
        report.topology_snapshot_fired,
        "topology snapshot must fire on first tick when cadence is 0"
    );
}

/// AG-12: Topology snapshot respects its cadence.
/// At t=299 s (after t=0 fired) the 300 s cadence has not elapsed.
/// At t=300 s exactly it fires again.
#[test]
fn ag12_topology_snapshot_respects_interval() {
    // Use new_for_testing with cadence=300_000 ms to avoid env-var pollution.
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None, 0, pool_dir, artifact);

    let t0 = UNIX_EPOCH + Duration::from_secs(9_000_000);
    let first = governor.tick(t0);
    assert!(first.topology_snapshot_fired, "first tick must fire (no prior)");

    let early = governor.tick(t0 + Duration::from_secs(299));
    assert!(!early.topology_snapshot_fired, "299 s < 300 s — must not fire");

    let due = governor.tick(t0 + Duration::from_secs(300));
    assert!(due.topology_snapshot_fired, "300 s elapsed — must fire");
}

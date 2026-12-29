// codechi:test rit
//! governor_hnsw_reclaim_tests.rs — AutonomicGovernor `hnsw_reclaim_fired` on the REM-BETA duty (K-290).
//!
//! Contract vectors 5-7 of `governor-duty-parity`. Each test's doc comment names its Swift
//! twin in camelCase (R-14). `GovernorReport::hnsw_reclaim_fired`, set by the REM-BETA duty
//! in `AutonomicGovernor::tick`, is the reference for the Swift
//! `AutonomicGovernor.GovernorReport.hnswReclaimFired` field.
//!
//! Success criteria:
//!   5. With a maintenance handle installed, the first BETA tick reports `hnsw_reclaim_fired`
//!      and dispatches exactly one `reclaim_superseded_generations` call.
//!   6. With no maintenance handle, the BETA tick reports `hnsw_reclaim_fired == false`.
//!   7. After a BETA tick, a tick 1 s later is not BETA-due: the flag stays false and no
//!      second reclaim is dispatched.
//!
//! Fixture: an InMemory estate, no SQLite I/O. Every other cadence is `u64::MAX`: topology
//! and pool reduce at construction, and graph analytics, centrality, preference and GC
//! through their setters. Each of those gates still opens on the first tick, because no fire
//! is recorded yet, and stays shut for the rest of the test. No graph-analytics handler is
//! installed, so its first-tick fire runs no scan. Only the BETA duty dispatches reclaim.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::hnsw_graph_maintenance::HNSWGraphMaintenance;

use crate::governor_graph_analytics_support::make_coordinator_and_handle;

// ---------------------------------------------------------------------------
// Infrastructure
// ---------------------------------------------------------------------------

/// REM-BETA cadence in seconds (`DreamingDaemon::BETA_CADENCE_SECS`, 7 days).
const BETA_CADENCE_SECS: u64 = 604_800;

/// The first instant at which BETA is due: epoch 1_000_000 + 604_800 + 1 s (contract t_beta).
fn t_beta() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000_000 + BETA_CADENCE_SECS + 1)
}

/// Test-local `HNSWGraphMaintenance` that counts `reclaim_superseded_generations` calls
/// through a shared counter.
///
/// `InMemoryHNSWGraphMaintenance` keeps its call records in plain `Vec` fields and no shared
/// handle, so once the box moves into the governor the test cannot read them back. This
/// conformer keeps its `Arc<AtomicUsize>` readable after the governor takes ownership.
struct CountingReclaim {
    reclaims: Arc<AtomicUsize>,
}

impl HNSWGraphMaintenance for CountingReclaim {
    fn compact_float_index_tombstones(&mut self, _now_epoch_secs: f64) -> bool {
        true
    }

    fn reclaim_superseded_generations(&mut self, _now_epoch_secs: f64) -> bool {
        self.reclaims.fetch_add(1, Ordering::SeqCst);
        true
    }
}

fn make_governor() -> AutonomicGovernor {
    let (coord, handle) = make_coordinator_and_handle("hnsw-reclaim-test");

    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        PathBuf::from("/dev/null"),
        PathBuf::from("/dev/null"),
    );
    gov.set_gc_sweep_cadence_ms(u64::MAX);
    gov.set_graph_analytics_cadence_ms(u64::MAX);
    gov.set_graph_centrality_cadence_ms(u64::MAX);
    gov.set_preference_cadence_ms(u64::MAX);
    gov
}

// ---------------------------------------------------------------------------
// 5. Maintenance installed: the BETA tick sets the flag and reclaims once
// ---------------------------------------------------------------------------

/// With an HNSW maintenance handle installed, the BETA tick at t_beta reports
/// `hnsw_reclaim_fired` and dispatches exactly one reclaim.
/// Swift twin: `betaWithMaintenanceSetsHnswReclaimFired`.
#[test]
fn beta_with_maintenance_sets_hnsw_reclaim_fired() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor();
    let reclaims = Arc::new(AtomicUsize::new(0));
    gov.set_hnsw_maintenance(Box::new(CountingReclaim {
        reclaims: Arc::clone(&reclaims),
    }));

    let report = gov.tick(t_beta());

    assert!(
        report.hnsw_reclaim_fired,
        "BETA tick with a maintenance handle installed must set hnsw_reclaim_fired"
    );
    assert_eq!(
        reclaims.load(Ordering::SeqCst),
        1,
        "reclaim_superseded_generations must be dispatched exactly once"
    );
}

// ---------------------------------------------------------------------------
// 6. No maintenance handle: the flag stays false
// ---------------------------------------------------------------------------

/// With no HNSW maintenance handle, the BETA tick at t_beta leaves `hnsw_reclaim_fired` false.
/// Swift twin: `betaWithoutMaintenanceLeavesHnswReclaimFiredFalse`.
#[test]
fn beta_without_maintenance_leaves_hnsw_reclaim_fired_false() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor();

    let report = gov.tick(t_beta());

    assert!(
        !report.hnsw_reclaim_fired,
        "BETA tick with no maintenance handle must leave hnsw_reclaim_fired false"
    );
}

// ---------------------------------------------------------------------------
// 7. A tick after BETA ran does not set the flag again
// ---------------------------------------------------------------------------

/// After the BETA tick at t_beta, the tick at t_beta + 1 s is not BETA-due. The flag stays
/// false and no second reclaim is dispatched.
/// Swift twin: `tickBeforeBetaDueLeavesHnswReclaimFiredFalse`.
#[test]
fn tick_before_beta_due_leaves_hnsw_reclaim_fired_false() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor();
    let reclaims = Arc::new(AtomicUsize::new(0));
    gov.set_hnsw_maintenance(Box::new(CountingReclaim {
        reclaims: Arc::clone(&reclaims),
    }));

    let first = gov.tick(t_beta());
    let second = gov.tick(t_beta() + Duration::from_secs(1));

    assert!(first.hnsw_reclaim_fired, "BETA tick at t_beta must set hnsw_reclaim_fired");
    assert!(
        !second.hnsw_reclaim_fired,
        "tick at t_beta + 1 s is not BETA-due and must leave hnsw_reclaim_fired false"
    );
    assert_eq!(
        reclaims.load(Ordering::SeqCst),
        1,
        "reclaim must still be dispatched exactly once across both ticks"
    );
}

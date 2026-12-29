// codechi:test rit
//! governor_graph_analytics_tests.rs — AutonomicGovernor graph-analytics duty (K-289).
//!
//! Contract vectors 1-4 of `governor-duty-parity`. The Swift reference is the
//! graph-analytics duty in `AutonomicGovernor.tick(now:)` and the
//! `AutonomicGovernor.GovernorReport.graphAnalyticsFired` field. Each test's doc comment
//! names its Swift twin in camelCase (R-14).
//!
//! Success criteria:
//!   1. Cadence 0 fires the duty on the first tick at epoch 4_000_000 s.
//!   2. With the default cadence (21 600 s), the first tick fires, ticks 1 s and 21 599 s
//!      later do not, and a tick 21 600 s after the first fires again (the gate is `>=`,
//!      boundary inclusive).
//!   3. The host handler receives the tick's injected `now`, unchanged, on each fire that
//!      follows an estate change.
//!   4. A handler failure still advances the cadence and records the estate change mark;
//!      the handler runs again only after the estate changes.
//!   5. A fire on an unchanged estate reports `graph_analytics_fired` but does not call the
//!      handler; the next fire after a write calls it.
//!
//! Fixture: an InMemory estate, no SQLite I/O. Topology and pool reduce cadences are
//! `u64::MAX` at construction, and centrality, preference and GC are set to `u64::MAX`
//! through their setters. Each of those gates still opens on the first tick, because no
//! fire is recorded yet, and stays shut for the rest of the test. None of those duties
//! calls the graph-analytics handler. The graph-analytics cadence stays at its default
//! unless a test sets it.
//!
//! Graph-centrality default cadence: the first tick fires, a tick 21 599 s later does not,
//! and a tick 21 600 s after the first fires again.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use neuron_kit::autonomic_governor::{AutonomicGovernor, GraphAnalyticsHandler};

use crate::governor_graph_analytics_support::{
    capture_drawer, make_coordinator_and_handle, make_governor, recording_handler, T0_SECS,
};

fn epoch_at(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn failing_handler(calls: Arc<AtomicUsize>) -> GraphAnalyticsHandler {
    Box::new(
        move |_coord: &Arc<Mutex<EstateCoordinator>>,
              _handle: &EstateHandle,
              _now: SystemTime|
              -> Result<(), String> {
            calls.fetch_add(1, Ordering::SeqCst);
            Err("graph analytics fixture failure".to_string())
        },
    )
}

#[test]
fn topology_snapshot_fires_on_first_tick_and_holds_until_cadence() {
    let _guard = crate::serial::shared();
    let (coord, handle) = make_coordinator_and_handle("graph-analytics-test");
    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None, u64::MAX,
        PathBuf::from("/dev/null"), PathBuf::from("/dev/null"),
    );
    gov.set_gc_sweep_cadence_ms(u64::MAX);
    gov.set_graph_centrality_cadence_ms(u64::MAX);
    gov.set_preference_cadence_ms(u64::MAX);
    let t0 = epoch_at(T0_SECS);

    assert!(gov.tick(t0).topology_snapshot_fired);
    assert!(!gov.tick(t0 + Duration::from_secs(299)).topology_snapshot_fired);
    assert!(gov.tick(t0 + Duration::from_secs(300)).topology_snapshot_fired);
}

#[test]
fn graph_centrality_fires_on_first_tick_and_holds_until_cadence() {
    let _guard = crate::serial::shared();
    let (mut gov, _, _) = make_governor();
    gov.set_graph_centrality_cadence_ms(600_000);
    let t0 = epoch_at(T0_SECS);

    assert!(gov.tick(t0).graph_centrality_fired);
    assert!(!gov.tick(t0 + Duration::from_secs(599)).graph_centrality_fired);
    assert!(gov.tick(t0 + Duration::from_secs(600)).graph_centrality_fired);
}

#[test]
fn preference_fires_on_first_tick_and_holds_until_cadence() {
    let _guard = crate::serial::shared();
    let (mut gov, _, _) = make_governor();
    gov.set_preference_cadence_ms(600_000);
    let t0 = epoch_at(T0_SECS);

    assert!(gov.tick(t0).preference_fired);
    assert!(!gov.tick(t0 + Duration::from_secs(599)).preference_fired);
    assert!(gov.tick(t0 + Duration::from_secs(600)).preference_fired);
}

// ---------------------------------------------------------------------------
// 1. Cadence 0 fires the duty on the first tick
// ---------------------------------------------------------------------------

/// With the graph-analytics cadence set to 0, the first tick at epoch 4_000_000 s reports
/// `graph_analytics_fired`.
/// Swift twin: `graphAnalyticsFiredOnFirstTick`.
#[test]
fn graph_analytics_fired_on_first_tick() {
    let _guard = crate::serial::shared();
    let (mut gov, _, _) = make_governor();
    gov.set_graph_analytics_cadence_ms(0);

    let report = gov.tick(epoch_at(4_000_000));

    assert!(
        report.graph_analytics_fired,
        "first tick with graph-analytics cadence 0 must report graph_analytics_fired"
    );
}

// ---------------------------------------------------------------------------
// 2. The default 21 600 s cadence gates the duty
// ---------------------------------------------------------------------------

/// With the default cadence (21 600 s, not overridden), the first tick at t0 fires, the ticks
/// at t0 + 1 s and t0 + 21 599 s do not, and the tick at t0 + 21 600 s fires again.
/// Swift twin: `graphAnalyticsRespectsInterval`.
#[test]
fn graph_analytics_respects_interval() {
    let _guard = crate::serial::shared();
    let (mut gov, _, _) = make_governor();
    let t0 = epoch_at(T0_SECS);

    let first = gov.tick(t0);
    let inside = gov.tick(t0 + Duration::from_secs(1));
    let just_before = gov.tick(t0 + Duration::from_secs(21_599));
    let boundary = gov.tick(t0 + Duration::from_secs(21_600));

    assert!(first.graph_analytics_fired, "first tick at t0 must fire");
    assert!(
        !inside.graph_analytics_fired,
        "tick at t0 + 1 s must not fire inside the 21 600 s default cadence"
    );
    assert!(
        !just_before.graph_analytics_fired,
        "tick at t0 + 21 599 s must not fire inside the 21 600 s default cadence"
    );
    assert!(
        boundary.graph_analytics_fired,
        "tick at t0 + 21 600 s must fire once the 21 600 s default cadence has elapsed"
    );
}

// ---------------------------------------------------------------------------
// 3. The handler receives the injected `now`
// ---------------------------------------------------------------------------

/// With a 600 s cadence, the handler runs on each tick the duty fires after an estate change,
/// and it receives that tick's injected `now` unchanged. The tick at t0 + 1 s does not fire,
/// and a drawer is written before t0 + 600 s, so the handler records exactly t0 and t0 + 600 s.
/// Swift twin: `graphAnalyticsHandlerReceivesInjectedNow`.
#[test]
fn graph_analytics_handler_receives_injected_now() {
    let _guard = crate::serial::shared();
    let (mut gov, coord, handle) = make_governor();
    gov.set_graph_analytics_cadence_ms(600_000);
    let recorded: Arc<Mutex<Vec<SystemTime>>> = Arc::new(Mutex::new(Vec::new()));
    gov.set_graph_analytics_handler(recording_handler(Arc::clone(&recorded)));

    let t0 = epoch_at(T0_SECS);
    let t_boundary = t0 + Duration::from_secs(600);
    let _ = gov.tick(t0);
    let _ = gov.tick(t0 + Duration::from_secs(1));
    capture_drawer(&coord, &handle, "graph analytics write", 1_000_000);
    let _ = gov.tick(t_boundary);

    let seen = recorded.lock().expect("recorder lock").clone();
    assert_eq!(
        seen,
        vec![t0, t_boundary],
        "handler must receive exactly the injected now of each fired tick"
    );
}

// ---------------------------------------------------------------------------
// 4. A failing handler keeps the cadence
// ---------------------------------------------------------------------------

#[test]
fn graph_analytics_handler_error_keeps_cadence() {
    let _guard = crate::serial::shared();
    let (mut gov, coord, handle) = make_governor();
    gov.set_graph_analytics_cadence_ms(600_000);
    let calls = Arc::new(AtomicUsize::new(0));
    gov.set_graph_analytics_handler(failing_handler(Arc::clone(&calls)));

    let t0 = epoch_at(T0_SECS);

    let first = gov.tick(t0);
    assert!(first.graph_analytics_fired, "first tick must fire even though the handler fails");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "handler must be called once on the first fire");

    let inside = gov.tick(t0 + Duration::from_secs(1));
    assert!(
        !inside.graph_analytics_fired,
        "tick at t0 + 1 s must not fire: a handler error must not reset the cadence"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "handler must not be called on a tick the cadence did not fire"
    );

    let boundary = gov.tick(t0 + Duration::from_secs(600));
    assert!(
        boundary.graph_analytics_fired,
        "tick at t0 + 600 s must fire again after a failed first fire"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1, "unchanged estate must not retry a failed handler");

    capture_drawer(&coord, &handle, "graph analytics after failure", 1_000_000);
    assert!(gov.tick(t0 + Duration::from_secs(1_200)).graph_analytics_fired);
    assert_eq!(calls.load(Ordering::SeqCst), 2, "changed estate must retry the handler");
}

// ---------------------------------------------------------------------------
// 5. An unchanged estate skips the handler
// ---------------------------------------------------------------------------

/// With a 600 s cadence, the tick at t0 calls the handler. The tick at t0 + 600 s fires on an
/// unchanged estate: it reports `graph_analytics_fired` but does not call the handler. After a
/// drawer is written, the tick at t0 + 1 200 s calls it, so the handler records t0 and
/// t0 + 1 200 s.
/// Swift twin: `graphAnalyticsSkipsUnchangedEstateAndRunsAfterChange`.
#[test]
fn graph_analytics_skips_unchanged_estate_and_runs_after_write() {
    let _guard = crate::serial::shared();
    let (mut gov, coord, handle) = make_governor();
    gov.set_graph_analytics_cadence_ms(600_000);
    let recorded: Arc<Mutex<Vec<SystemTime>>> = Arc::new(Mutex::new(Vec::new()));
    gov.set_graph_analytics_handler(recording_handler(Arc::clone(&recorded)));

    let t0 = epoch_at(T0_SECS);
    let t_after_write = t0 + Duration::from_secs(1_200);
    let _ = gov.tick(t0);
    assert_eq!(recorded.lock().expect("recorder lock").clone(), vec![t0], "t0 must call the handler");

    let unchanged = gov.tick(t0 + Duration::from_secs(600));
    assert!(unchanged.graph_analytics_fired, "t0 + 600 s must report the cadence fire");
    assert_eq!(
        recorded.lock().expect("recorder lock").clone(),
        vec![t0],
        "t0 + 600 s on an unchanged estate must not call the handler"
    );

    capture_drawer(&coord, &handle, "graph analytics write", 1_000_000);
    let _ = gov.tick(t_after_write);
    assert_eq!(
        recorded.lock().expect("recorder lock").clone(),
        vec![t0, t_after_write],
        "the fire after a write must call the handler"
    );
}

// ---------------------------------------------------------------------------
// 6. Graph-centrality default cadence
// ---------------------------------------------------------------------------

/// With the graph-centrality cadence left at its default, the first tick fires, the tick at
/// t0 + 21 599 s does not, and the tick at t0 + 21 600 s fires again.
/// Swift twin: `graphCentralityDefaultCadenceIsSixHours`.
#[test]
fn graph_centrality_default_cadence_is_six_hours() {
    let _guard = crate::serial::shared();
    let (coord, handle) = make_coordinator_and_handle("graph-analytics-test");
    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, u64::MAX, None, u64::MAX,
        PathBuf::from("/dev/null"), PathBuf::from("/dev/null"),
    );
    gov.set_gc_sweep_cadence_ms(u64::MAX);
    gov.set_preference_cadence_ms(u64::MAX);
    let t0 = epoch_at(T0_SECS);

    assert!(gov.tick(t0).graph_centrality_fired, "first tick must fire");
    assert!(
        !gov.tick(t0 + Duration::from_secs(21_599)).graph_centrality_fired,
        "t0 + 21 599 s must not fire inside the 21 600 s default cadence"
    );
    assert!(
        gov.tick(t0 + Duration::from_secs(21_600)).graph_centrality_fired,
        "t0 + 21 600 s must fire once the 21 600 s default cadence has elapsed"
    );
}

// codechi:test rit
// ── Dreaming-signal helpers ─────────────────────────────────────────
// Past 150 lines: its five dreaming-signal tests and the helpers only they use.

use std::sync::{Arc, Mutex};

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::verbs::frames::ProposeFrame as VerbProposeFrame;
use genius_locus_kit::{
    default_standing_signal_specs, DreamingSignal, EstateCoordinator,
    SchedulerCoordinatorDispatcher, SchedulerProposalKind, SchedulerSignalReport as SignalReport,
    SchedulerSignalRouteOutcome as SignalRouteOutcome, SerialLaneScheduler,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

use super::support::{
    fire, first_fire_nanos, inmem_signals_queue, make_empty_vector_store, CAPTURE_NOW_MS,
    T0_MILLIS, T0_NANOS,
};

/// Open one estate on a shared coordinator for the live-dispatcher test.
/// Mirrors open_estate_shared in coordinator_dispatcher_tests/support.rs.
fn open_estate_shared() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(CAPTURE_NOW_MS, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("estate open");
    (Arc::new(Mutex::new(coord)), handle)
}

/// Capture one drawer through the shared coordinator and return its row id.
/// Mirrors capture_one in coordinator_dispatcher_tests/support.rs.
fn capture_one(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    content: &str,
) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    coord
        .lock()
        .expect("lock")
        .capture(handle, frame, CAPTURE_NOW_MS)
        .expect("capture")
        .id
        .clone()
}

/// The scheduler's handle id for an estate. Mirrors handle_id in
/// coordinator_dispatcher_tests/support.rs.
fn handle_id(handle: &EstateHandle) -> String {
    uuid::Uuid::from_bytes(handle.estate_uuid).to_string()
}

/// A scheduler whose Propose emissions reach the coordinator, so a Propose
/// emission would write a row. Same wiring as coordinator_dispatcher_tests/verb_landing.rs f1.
fn make_live_scheduler(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
) -> SerialLaneScheduler<SchedulerCoordinatorDispatcher> {
    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(coord), handle);
    let (queue, hlc) = inmem_signals_queue();
    SerialLaneScheduler::new(handle_id(&handle), dispatcher, queue, None, hlc)
}

/// The verb each route outcome in a report names. Routed,
/// RoutedButVerbStubbed and RouteFailed each name one; DiagnosticRecorded (the
/// ack a diagnostic leaves behind) names none and is skipped.
fn verb_outcomes(report: &SignalReport) -> Vec<String> {
    report
        .recent_outcomes
        .iter()
        .filter_map(|o| match o {
            SignalRouteOutcome::Routed { verb }
            | SignalRouteOutcome::RoutedButVerbStubbed { verb }
            | SignalRouteOutcome::RouteFailed { verb, .. } => Some(verb.clone()),
            SignalRouteOutcome::DiagnosticRecorded => None,
        })
        .collect()
}

/// Assert a fired dreaming report is one emission: exactly one diagnostic with
/// this title and detail, and no verb outcome. A routed or stubbed propose
/// would add a second emission and a verb outcome, so this fails on either.
fn assert_single_diagnostic(report: &SignalReport, title: &str, detail: &str) {
    assert_eq!(report.emission_count, 1, "one emission per fire: {:?}", report);
    assert_eq!(
        report.recent_diagnostics.len(),
        1,
        "exactly one diagnostic: {:?}",
        report.recent_diagnostics
    );
    assert_eq!(report.recent_diagnostics[0].title, title);
    assert_eq!(report.recent_diagnostics[0].detail, detail);
    let verbs = verb_outcomes(report);
    assert!(verbs.is_empty(), "no verb outcome; got {:?}", verbs);
}

/// The shipped default set with every injected cycle None, in the same
/// positional form as default_standing_signal_specs_returns_six_specs_with_interval_triggers.
fn default_specs_with_no_cycles() -> Vec<genius_locus_kit::SchedulerSignalSpec> {
    let store = make_empty_vector_store();
    default_standing_signal_specs(store, "test-model", None, None, None, None, None, None, None, None, None, None, None, None, None, None)
}

// Parity with Swift's dreamingSignalReportsCycleCompleteDiagnostic: a cycle
// that reports one proposal emits one diagnostic and routes no verb.
#[test]
fn dreaming_signal_reports_cycle_complete_diagnostic() {
    let spec = DreamingSignal::spec(Arc::new(|| Ok::<i64, String>(1)));
    let report = fire(spec);
    assert_eq!(report.name, "dreaming-daemon");
    assert_single_diagnostic(
        &report,
        "dreaming-daemon.cycle.complete",
        "proposals emitted this cycle: 1",
    );
}

// Parity with Swift's dreamingSignalEmitsZeroProposalsForEmptyEstate: an
// empty cycle still reports its completion, with a zero count.
#[test]
fn dreaming_signal_emits_zero_proposals_for_empty_estate() {
    let spec = DreamingSignal::spec(Arc::new(|| Ok::<i64, String>(0)));
    let report = fire(spec);
    assert_eq!(report.name, "dreaming-daemon");
    assert_single_diagnostic(
        &report,
        "dreaming-daemon.cycle.complete",
        "proposals emitted this cycle: 0",
    );
}

// Parity with Swift's dreamingSignalReportsCycleErrorAsDiagnostic: a failed
// cycle is reported as a cycle.error diagnostic, not as a verb call.
#[test]
fn dreaming_signal_reports_cycle_error_as_diagnostic() {
    let spec = DreamingSignal::spec(Arc::new(|| {
        Err::<i64, String>("dreaming cycle failed".to_string())
    }));
    let report = fire(spec);
    assert_eq!(report.name, "dreaming-daemon");
    assert_single_diagnostic(&report, "dreaming-daemon.cycle.error", "dreaming cycle failed");
}

// GATE 1, parity with Swift's dreamingSignalCyclePersistingNProposalsLeavesNRows.
// Real estate with a live CoordinatorDispatcher, so a Propose emission would
// write a row. The daemon cycle files three proposals itself through the
// coordinator's propose verb, as EstateDreamingSink does, and returns 3. The
// signal must not route them a second time: three rows, not six. The row count
// is asserted before the report, so a second write fails on the rows it left.
#[test]
fn dreaming_signal_cycle_persisting_n_proposals_leaves_n_rows() {
    const N: i64 = 3;
    let (coord, handle) = open_estate_shared();
    let row_id = capture_one(&coord, &handle, "dreaming target content");

    let cycle_coord = Arc::clone(&coord);
    let cycle_target = row_id.clone();
    let cycle = Arc::new(move || -> Result<i64, String> {
        let guard = cycle_coord
            .lock()
            .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
        for n in 0..N {
            let frame = VerbProposeFrame {
                target: cycle_target.clone(),
                kind: SchedulerProposalKind::MiningPattern,
                justification: Some(format!("dreaming cycle proposal {n}")),
            };
            guard
                .propose(&handle, frame, T0_MILLIS)
                .map_err(|e| format!("propose {n} failed: {e:?}"))?;
        }
        Ok(N)
    });

    let mut scheduler = make_live_scheduler(&coord, handle);
    let id = scheduler.register(DreamingSignal::spec(cycle), T0_NANOS);
    scheduler.tick(first_fire_nanos(DreamingSignal::DEFAULT_CADENCE_SECONDS)).expect("tick");

    let proposals = coord
        .lock()
        .expect("lock")
        .recall_proposals(&handle)
        .expect("recall_proposals");
    assert_eq!(
        proposals.len(),
        3,
        "three cycle proposals, not six: the signal must not route them again"
    );
    assert!(proposals.iter().all(|p| p.target_row_id == row_id));

    let report = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("registered signal appears in the report");
    assert_eq!(report.name, "dreaming-daemon");
    assert_single_diagnostic(
        &report,
        "dreaming-daemon.cycle.complete",
        "proposals emitted this cycle: 3",
    );
}

// GATE 2, parity with Swift's dreamingSignalRegisteredWithoutDaemonRecordsNotWired.
// The shipped default set, with no daemon cycle injected, carries a not-wired
// dreaming signal: firing it reports that no cycle ran and routes nothing.
#[test]
fn dreaming_signal_registered_without_daemon_records_not_wired() {
    let spec = default_specs_with_no_cycles()
        .into_iter()
        .find(|s| s.name == "dreaming-daemon")
        .expect("default set carries the dreaming-daemon signal");
    let report = fire(spec);
    assert_eq!(report.name, "dreaming-daemon");
    assert_single_diagnostic(
        &report,
        "dreaming-daemon.not-wired",
        "no dreaming daemon is wired to this signal; no cycle ran",
    );
}

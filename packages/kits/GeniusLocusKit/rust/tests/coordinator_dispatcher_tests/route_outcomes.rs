// codechi:test zit
//! Invariant 3 and the outcome guards: a verb failure records RouteFailed,
//! the NoopDispatcher records RoutedButVerbStubbed, and diagnostics bypass
//! the dispatcher.
//! Past 150 lines: invariant 3 and its outcome guards, three tests (the first alone 49 lines), just
//! over the limit.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerCoordinatorDispatcher,
    SchedulerDiagnosticReport as DiagnosticReport, SchedulerNoopDispatcher,
    SchedulerProposalFrame as ProposalFrame, SchedulerProposalKind as ProposalKind,
    SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalRouteOutcome as SignalRouteOutcome,
    SchedulerSignalSpec as SignalSpec, SchedulerSignalState as SignalState,
    SchedulerSignalTrigger as SignalTrigger, SerialLaneScheduler,
};

use super::support::{handle_id, inmem_signals_queue, open_estate_shared, NOW_NS};

// ── Test 3: Error propagation from verb failure ─────────────────────

/// Force test F-3: when the dispatcher's verb call fails (target row
/// does not exist — a DrawerNotFound error from the estate), the
/// outcome is RouteFailed, not silently dropped.
///
/// This covers the `Err(reason) => RouteFailed` arm in
/// apply_emission, parity of Swift's `routeFailed(verb:reason:)` catch.
#[test]
fn f3_verb_failure_records_route_failed() {
    let (coord, handle) = open_estate_shared();

    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(&coord), handle);
    let hid = handle_id(&handle);
    let (queue, hlc) = inmem_signals_queue();
    let mut scheduler = SerialLaneScheduler::new(hid.clone(), dispatcher, queue, None, hlc);

    // Emit a proposal targeting a row that does not exist. The
    // coordinator's Estate::propose will return DrawerNotFound, which
    // remap() translates to VerbError::UnderlyingEstateFailure. The
    // dispatcher propagates this as Err(reason).
    let spec = SignalSpec {
        name: "failing-proposer".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| {
            vec![SignalEmission::Propose(ProposalFrame {
                target: "nonexistent-row".into(),
                kind: ProposalKind::TestPropose,
                justification: None,
            })]
        }),
    };
    let sig_id = scheduler.register(spec, NOW_NS);
    scheduler.tick(NOW_NS + 5_000_000_000).expect("tick");

    let report = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == sig_id)
        .expect("signal report");
    assert_eq!(report.recent_outcomes.len(), 1);
    match &report.recent_outcomes[0] {
        SignalRouteOutcome::RouteFailed { verb, reason } => {
            assert_eq!(verb, "propose", "RouteFailed verb must be propose");
            assert!(
                !reason.is_empty(),
                "RouteFailed reason must carry the error detail"
            );
        }
        other => panic!(
            "expected RouteFailed for nonexistent target, got {:?}",
            other
        ),
    }
}

// ── Test 5: NoopDispatcher still records RoutedButVerbStubbed ───────

/// Regression guard: NoopDispatcher behaviour is unchanged after the
/// now_nanos parameter addition. Tests that used NoopDispatcher
/// (scheduler_parity/verb_routing.rs) continue to see RoutedButVerbStubbed.
#[test]
fn f5_noop_dispatcher_still_records_routed_but_verb_stubbed() {
    let (queue, hlc) = inmem_signals_queue();
    let mut s = SerialLaneScheduler::new("noop-estate".to_string(), SchedulerNoopDispatcher, queue, None, hlc);
    let spec = SignalSpec {
        name: "noop-check".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| {
            vec![SignalEmission::Propose(ProposalFrame {
                target: "any".into(),
                kind: ProposalKind::TestPropose,
                justification: None,
            })]
        }),
    };
    let id = s.register(spec, NOW_NS);
    s.tick(NOW_NS + 5_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(
        report.recent_outcomes,
        vec![SignalRouteOutcome::RoutedButVerbStubbed { verb: "propose".into() }],
        "NoopDispatcher must still produce RoutedButVerbStubbed"
    );
}

// ── Test 6: Diagnostic emission unaffected by dispatcher type ───────

/// Diagnostic emissions bypass the dispatcher entirely and are
/// recorded directly in `recent_diagnostics`. This must hold for
/// both the CoordinatorDispatcher and the NoopDispatcher.
#[test]
fn f6_diagnostic_emission_bypasses_dispatcher() {
    let (coord, handle) = open_estate_shared();

    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(&coord), handle);
    let hid = handle_id(&handle);
    let (queue, hlc) = inmem_signals_queue();
    let mut s = SerialLaneScheduler::new(hid, dispatcher, queue, None, hlc);

    let spec = SignalSpec {
        name: "diag-bypass".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "health-check".into(),
                detail: "all clear".into(),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    let id = s.register(spec, NOW_NS);
    s.tick(NOW_NS + 5_000_000_000).expect("tick");

    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(
        report.recent_outcomes,
        vec![SignalRouteOutcome::DiagnosticRecorded],
        "Diagnostic emission outcome must be DiagnosticRecorded"
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "health-check");
    assert_eq!(report.state, SignalState::LastRan);
}

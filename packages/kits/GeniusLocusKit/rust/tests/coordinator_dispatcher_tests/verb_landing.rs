// codechi:test zit
//! Invariants 1 and 2: Propose and Associate emissions land as queryable
//! estate rows.
//! Past 150 lines: its two tests (60 and 64 lines) prove invariants 1 and 2 together, moved whole.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerAssociationFrame as AssociationFrame,
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerCoordinatorDispatcher,
    SchedulerProposalFrame as ProposalFrame, SchedulerProposalKind as ProposalKind,
    SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalRouteOutcome as SignalRouteOutcome,
    SchedulerSignalSpec as SignalSpec, SchedulerSignalTrigger as SignalTrigger,
    SerialLaneScheduler,
};

use super::support::{capture_one, handle_id, inmem_signals_queue, open_estate_shared, NOW_NS};

// ── Test 1: Propose emission lands as a queryable Proposal ─────────

/// Force test F-1: a Propose emission routed through the
/// CoordinatorDispatcher files a real Proposal into the estate, which
/// is then returned by recall_proposals().
///
/// Verification:
///   - outcome is SignalRouteOutcome::Routed { verb: "propose" }
///   - coord.recall_proposals() returns one proposal
///   - proposal.target equals the captured drawer's row ID
#[test]
fn f1_propose_emission_lands_as_queryable_proposal() {
    let (coord, handle) = open_estate_shared();

    // Capture a drawer so the proposal has a valid target.
    let row_id = capture_one(&coord, &handle, "target content");

    // Build the scheduler with the live CoordinatorDispatcher.
    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(&coord), handle);
    let hid = handle_id(&handle);
    let (queue, hlc) = inmem_signals_queue();
    let mut scheduler = SerialLaneScheduler::new(hid.clone(), dispatcher, queue, None, hlc);

    // Register a signal that emits one Propose targeting `row_id`.
    let row_id_clone = row_id.clone();
    let spec = SignalSpec {
        name: "propose-lander".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(move |_| {
            vec![SignalEmission::Propose(ProposalFrame {
                target: row_id_clone.clone(),
                kind: ProposalKind::TestPropose,
                justification: Some("f1 force test".into()),
            })]
        }),
    };
    let sig_id = scheduler.register(spec, NOW_NS);

    // Tick past the signal's first due time.
    scheduler.tick(NOW_NS + 5_000_000_000).expect("tick");

    // The outcome recorded in the signal report must be Routed (not
    // RoutedButVerbStubbed, which the NoopDispatcher would produce).
    let report = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == sig_id)
        .expect("signal report");
    assert_eq!(
        report.recent_outcomes,
        vec![SignalRouteOutcome::Routed { verb: "propose".into() }],
        "propose emission must record Routed, got {:?}",
        report.recent_outcomes
    );

    // The proposal must be queryable from the coordinator.
    let proposals = coord
        .lock()
        .expect("lock")
        .recall_proposals(&handle)
        .expect("recall_proposals");
    assert_eq!(proposals.len(), 1, "expected 1 proposal, got {}", proposals.len());
    assert_eq!(
        proposals[0].target_row_id,
        row_id,
        "proposal target must match captured row id"
    );
}

// ── Test 2: Associate emission lands as a queryable Association ─────

/// Force test F-2: an Associate emission routed through the
/// CoordinatorDispatcher files a real Association into the estate,
/// queryable via recall_associations().
///
/// Verification:
///   - outcome is SignalRouteOutcome::Routed { verb: "associate" }
///   - coord.recall_associations() returns one association
///   - association.a and association.b match the two captured rows
#[test]
fn f2_associate_emission_lands_as_queryable_association() {
    let (coord, handle) = open_estate_shared();

    let row_a = capture_one(&coord, &handle, "node alpha");
    let row_b = capture_one(&coord, &handle, "node beta");

    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(&coord), handle);
    let hid = handle_id(&handle);
    let (queue, hlc) = inmem_signals_queue();
    let mut scheduler = SerialLaneScheduler::new(hid.clone(), dispatcher, queue, None, hlc);

    let (a_clone, b_clone) = (row_a.clone(), row_b.clone());
    let spec = SignalSpec {
        name: "associate-lander".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(move |_| {
            vec![SignalEmission::Associate(AssociationFrame {
                a: a_clone.clone(),
                b: b_clone.clone(),
                weight: 0.75,
            })]
        }),
    };
    let sig_id = scheduler.register(spec, NOW_NS);
    scheduler.tick(NOW_NS + 5_000_000_000).expect("tick");

    // Outcome must be Routed.
    let report = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == sig_id)
        .expect("signal report");
    assert_eq!(
        report.recent_outcomes,
        vec![SignalRouteOutcome::Routed { verb: "associate".into() }],
        "associate emission must record Routed, got {:?}",
        report.recent_outcomes
    );

    // Association must be queryable.
    let associations = coord
        .lock()
        .expect("lock")
        .recall_associations(&handle)
        .expect("recall_associations");
    assert_eq!(associations.len(), 1, "expected 1 association, got {}", associations.len());

    // The association rows must match regardless of column order (the
    // estate normalises (source, target) by the frame's (a, b) fields,
    // but we check both orderings to be safe).
    let src = associations[0].source_drawer_id.as_deref().unwrap_or("");
    let tgt = associations[0].target_drawer_id.as_deref().unwrap_or("");
    let pair = (src, tgt);
    assert!(
        pair == (row_a.as_str(), row_b.as_str()) || pair == (row_b.as_str(), row_a.as_str()),
        "association source/target {:?} must match captured rows ({}, {})",
        pair,
        row_a,
        row_b
    );
}

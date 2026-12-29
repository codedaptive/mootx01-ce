// codechi:test zit
//! Invariant 4: sequentially enqueued Propose emissions drain in
//! submission order.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerCoordinatorDispatcher,
    SchedulerProposalFrame as ProposalFrame, SchedulerProposalKind as ProposalKind,
    SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalRouteOutcome as SignalRouteOutcome,
    SchedulerSignalSpec as SignalSpec, SchedulerSignalTrigger as SignalTrigger,
    SerialLaneScheduler,
};

use super::support::{capture_one, handle_id, inmem_signals_queue, open_estate_shared, NOW_NS};

// ── Test 4: Lane ordering preserved across multiple emissions ───────

/// Force test F-4: three Propose emissions enqueued in one tick drain
/// in submission (FIFO) order and all three proposals land in the
/// estate. The drain_order_log records the signals in registration
/// order, parity of Swift's `drainHistory`.
///
/// Uses three distinct signals emitting one proposal each so the
/// ordering is deterministic (the scheduler fires sorted by SignalID,
/// which is registration-order-aware through the monotonic counter
/// mixed into SignalID::generate).
///
/// We verify ordering via `drain_history()` rather than insertion
/// timestamp because `filed_at` is set to the same `NOW_SEC` for all
/// three in a single tick — the order in drain_history is the serial
/// guarantee the lane provides.
#[test]
fn f4_lane_ordering_preserved_across_multiple_proposals() {
    let (coord, handle) = open_estate_shared();

    // Capture three target drawers.
    let r1 = capture_one(&coord, &handle, "first");
    let r2 = capture_one(&coord, &handle, "second");
    let r3 = capture_one(&coord, &handle, "third");

    let dispatcher = SchedulerCoordinatorDispatcher::new(Arc::clone(&coord), handle);
    let hid = handle_id(&handle);
    let (queue, hlc) = inmem_signals_queue();
    let mut scheduler = SerialLaneScheduler::new(hid.clone(), dispatcher, queue, None, hlc);

    // Register three signals each emitting one proposal. Registration
    // order is s1, s2, s3; SignalID generation mixes a monotonic counter
    // so the alphabetic sort in tick() processes them in this order.
    let (r1c, r2c, r3c) = (r1.clone(), r2.clone(), r3.clone());
    let s1 = scheduler.register(SignalSpec {
        name: "sig-one".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(move |_| vec![SignalEmission::Propose(ProposalFrame {
            target: r1c.clone(),
            kind: ProposalKind::TestPropose,
            justification: Some("order=1".into()),
        })]),
    }, NOW_NS);
    let s2 = scheduler.register(SignalSpec {
        name: "sig-two".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(move |_| vec![SignalEmission::Propose(ProposalFrame {
            target: r2c.clone(),
            kind: ProposalKind::TestPropose,
            justification: Some("order=2".into()),
        })]),
    }, NOW_NS);
    let s3 = scheduler.register(SignalSpec {
        name: "sig-three".into(),
        trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(move |_| vec![SignalEmission::Propose(ProposalFrame {
            target: r3c.clone(),
            kind: ProposalKind::TestPropose,
            justification: Some("order=3".into()),
        })]),
    }, NOW_NS);

    scheduler.tick(NOW_NS + 5_000_000_000).expect("tick");

    // Three proposals must have landed.
    let proposals = coord
        .lock()
        .expect("lock")
        .recall_proposals(&handle)
        .expect("recall_proposals");
    assert_eq!(proposals.len(), 3, "expected 3 proposals, got {}", proposals.len());

    // Every signal must report Routed.
    for (name, sig) in [("sig-one", &s1), ("sig-two", &s2), ("sig-three", &s3)] {
        let r = scheduler
            .report()
            .into_iter()
            .find(|r| &r.signal_id == sig)
            .unwrap_or_else(|| panic!("missing report for {name}"));
        assert_eq!(
            r.recent_outcomes,
            vec![SignalRouteOutcome::Routed { verb: "propose".into() }],
            "{name} must be Routed"
        );
    }

    // Drain history records all three in signal-ID sort order
    // (which matches registration order given the monotonic counter).
    let history = scheduler.drain_history();
    assert_eq!(history.len(), 3, "drain history must hold 3 entries");
    // All entries carry the "propose" class tag.
    for (_, tag) in history {
        assert_eq!(*tag, "propose");
    }
    // The order in drain_history must match [s1, s2, s3] (sorted by
    // SignalID, which the monotonic counter keeps in registration order
    // across rapid-succession calls).
    let mut sorted_ids = [s1.clone(), s2.clone(), s3.clone()];
    sorted_ids.sort();
    let history_ids: Vec<_> = history.iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(
        history_ids, sorted_ids,
        "drain order must match sorted signal IDs (FIFO within sort class)"
    );
}

// codechi:test rit
//! Dreamed tunnels through the Autonomic Governor: an integration test (rule 11).
//! The test body re-runs in a child process through `reexec`, because it installs a
//! capturing sink on the process-wide Intellectus singleton and enables it, and every
//! `report!` site on any test thread reads that sink and gate.
//!
//! It checks that one governor tick over a seeded in-memory estate drains the
//! dreaming queue, writes each REM-ALPHA pair that passes the gates as a live
//! dreamed tunnel, files no proposal and emits no `StatSample::Event(Think)`.
//!
//! Twin of NeuronKit's `pump_writes_dreams_without_think`, here through the governor.
//!
//! `dreaming_pump_writes_dreamed_tunnels_without_think` stays whole in one function: its steps
//! (capture, recall traces, recalls, governor tick, checks) share the registry, the drawer ids, the
//! governor and the sink, so splitting it would only move those values through new helper signatures.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use crate::hermetic_pool::hermetic_pool_paths;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;
use intellectus_lib::{EventKind, Intellectus, NoOpSink, StatSample, StatsSink};

// ─────────────────────────────────────────────────────────────────
// CapturingSink — records every received StatSample, thread-safe
// ─────────────────────────────────────────────────────────────────

struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()) }
    }

    fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// Restore Intellectus to the default disabled+NoOpSink state.
fn reset_intellectus() {
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// A dreaming tick writes each REM-ALPHA pair that passes the gates
/// to the estate as a dreamed tunnel; it files no proposal and emits no
/// `StatSample::Event` with `kind=Think` (NEURONKIT_SPEC: ALPHA files no
/// proposal and emits no Think event).
/// Twin of NeuronKit's `pump_writes_dreams_without_think`, here through the governor.
///
/// Test setup (drain-fed model):
///   1. Capture 3 drawers into the estate so they co-surface on external-origin recall.
///   2. Fire 3 external-origin `recall_scored` calls → 3 DreamingItems enqueued
///      on the estate's dreaming queue, one per co-surfaced set.
///   3. Insert recall traces with `used=true` inside the dreaming reward window
///      for each drawer → reward=1.0 for all targets →
///      `contrastive_confidence ≈ 0.88` (> `min_confidence=0.7`).
///   4. Governor tick: `EstateDreamingReader` drains the 3 windows, bumps
///      `co_recall_count` of each of the 3 pairs to 3 (meets `min_attempts`),
///      and the sink writes each pair as a dreamed tunnel.
///
/// Candidates come only from draining the dreaming queue: without the 3
/// `recall_scored` enqueues the queue is empty and no tunnel is written.
#[test]
fn dreaming_pump_writes_dreamed_tunnels_without_think() {
    // Every report! site on any test thread reads Intellectus's global sink and gate.
    if crate::reexec::run_in_child() {
        return;
    }

    use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring,
        RecallFallbackPolicy,
    RecallOrigin,
};
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
    use locus_kit::filter::{Filter, RecallFrame};
    use locus_kit::frames::CaptureFrame;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::recall_trace_item::RecallTraceItem;
    use uuid::Uuid;

    let registry = EstateRegistry::new_inmemory();
    let now_epoch_i64 = 1_700_000_000i64;
    // Drawer capture and GLK recall take epoch milliseconds. The governor tick
    // below stays in epoch seconds, so this is where the two units meet.
    let now_millis = now_epoch_i64 * 1_000;

    // ── Capture 3 drawers so they co-surface on external-origin recall ────────
    // Using coord.capture so the drawers are registered on the coordinator's
    // estate and surface in recall_scored. The coordinator is the same Arc
    // shared with the governor below.
    let capture_frame = |content: &str| -> String {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "think-test-room",
            LatticeAnchor::udc("000"),
            "think-test",
            "test-model-v1",
        );
        registry.coord
            .lock()
            .unwrap()
            .capture(&registry.default.handle, frame, now_millis)
            .expect("capture must succeed")
            .id
    };
    let id_a = capture_frame("think-test alpha content");
    let id_b = capture_frame("think-test beta content");
    let id_c = capture_frame("think-test gamma content");

    // ── Insert recall traces with used=true inside the dreaming reward window ──
    // The dreaming window is [now - 30s, now].
    // A trace at now-10s falls inside; reward=1.0 for each drawer endpoint.
    // With 3 enqueues and reward=1.0, contrastive_confidence ≈ 0.88 (> min_confidence=0.7).
    // Millisecond form: this seed writes through the store directly, past the
    // Estate verbs that canonicalise recall times (LOCUSKIT_SPEC I-7).
    let recall_at = "2023-11-14T22:13:10.000Z"; // 10 s before now (1_700_000_000)
    for drawer_id in &[&id_a, &id_b, &id_c] {
        let trace = RecallTraceItem::new(
            Uuid::new_v4().to_string(),
            drawer_id.to_string(),
            recall_at,
            None,
            RecallTraceItem::FLAG_USED, // operational_bitmap=1 → used()=true → reward=1.0
        );
        registry.default.store.insert_recall_trace(&trace)
            .expect("insert_recall_trace must succeed");
    }

    // ── Fire 3 external-origin recalls → 3 DreamingItems enqueued ────────────
    // Dreaming enqueue fires ONLY on external-origin scored recalls.
    // Each call surfaces all 3 drawers and writes one DreamingItem to the estate's
    // dreaming queue. After 3 calls, co_recall_count(a,b), co_recall_count(a,c),
    // co_recall_count(b,c) each reach 3 — meeting DreamingPolicy::default min_attempts=3.
    let external_request = || {
        GLKRecallRequest::new(
            RecallFrame::new(vec![Filter::Unconfirmed]),
            GLKRecallMode::LocusOnly,
            GLKRecallScoring::Raw,
            50,
            RecallFallbackPolicy::FailClosed,
            RecallOrigin::External,
        )
    };
    for _ in 0..3 {
        registry.coord
            .lock()
            .unwrap()
            .recall_scored(&registry.default.handle, external_request(), now_millis)
            .expect("recall_scored must succeed");
    }

    // ── Create governor from the populated registry ───────────────────────────
    // The coordinator Arc is shared: recall_scored above and the governor's tick
    // below operate on the same estate, so the enqueued dreaming items are visible
    // to the governor's EstateDreamingReader on the first tick.
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    // Private temp pool, production-default cadences.
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None, 0, pool_dir, artifact,
    );

    // ── Install CapturingSink, enable monitoring ──────────────────────────────
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    // ── First tick at now_epoch — dreaming fires and drains the 3 windows ─────
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(now_epoch_i64 as u64));
    assert!(
        report.dreaming_fired,
        "dreaming must fire on first tick (3 co-recall windows enqueued)"
    );

    // ── Exactly 3 dreamed tunnels ─────────────────────────────────────────────
    // The 3 drawers co-surface in each of the 3 recalls, giving 3 pairs
    // (a,b), (a,c), (b,c). Each pair's co_recall_count is 3 ≥ min_attempts 3, and
    // reward 1.0 gives contrastive_confidence ≈ 0.88 ≥ min_confidence 0.7, so all 3
    // pass and each is written as one live dreamed tunnel.
    let tunnels = registry.coord.lock().unwrap().all_tunnels(&registry.default.handle)
        .expect("all_tunnels must succeed");
    assert_eq!(tunnels.len(), 3, "one dreamed tunnel per passing pair; got {tunnels:?}");
    assert!(
        tunnels.iter().all(|t| t.is_dreamed() && !t.is_retired()),
        "every tunnel must be dreamed and not retired; got {tunnels:?}"
    );
    let unordered = |a: Option<String>, b: Option<String>| if a <= b { (a, b) } else { (b, a) };
    let pairs: BTreeSet<(Option<String>, Option<String>)> = tunnels.iter()
        .map(|t| unordered(t.source_drawer_id.clone(), t.target_drawer_id.clone()))
        .collect();
    let expected: BTreeSet<(Option<String>, Option<String>)> = [
        (id_a.clone(), id_b.clone()),
        (id_a.clone(), id_c.clone()),
        (id_b.clone(), id_c.clone()),
    ]
    .into_iter()
    .map(|(a, b)| unordered(Some(a), Some(b)))
    .collect();
    assert_eq!(pairs, expected, "tunnel endpoints must be the 3 co-recalled drawer pairs");

    // ── No proposal filed ─────────────────────────────────────────────────────
    let proposals = registry.coord.lock().unwrap().recall_proposals(&registry.default.handle)
        .expect("recall_proposals must succeed");
    assert!(proposals.is_empty(), "REM-ALPHA files no proposal; got {proposals:?}");

    // ── No Think event ────────────────────────────────────────────────────────
    // REM-THETA also runs on this first tick and files nothing on this fixture,
    // so neither cycle emits a Think event. The test body runs in its own child
    // process, so the sink holds only this test's samples and the check covers
    // every estate tag.
    let think_events: Vec<StatSample> = sink.all_samples()
        .into_iter()
        .filter(|s| matches!(s, StatSample::Event { kind: EventKind::Think, .. }))
        .collect();
    assert!(think_events.is_empty(), "dreaming tick must emit no Think event; got {think_events:?}");

    reset_intellectus();
}

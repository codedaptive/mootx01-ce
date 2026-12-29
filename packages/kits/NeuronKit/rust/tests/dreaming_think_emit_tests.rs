// codechi:test rit
//! Think events from the dreaming proposal write seam.
//!
//! Contract under test: when `EstateDreamingSink::propose` receives `Ok(p)` from
//! `EstateCoordinator::propose`, it reports one event
//! `StatSample::Event { kind: Think, noun_type: NounType::Proposal, row_id: p.id,
//! estate: <uppercase hyphenated estate UUID>, ts: SINK_NOW_MS as f64 / 1000.0 }`.
//! The estate string is the UUID as Swift's `uuidString` renders it (the helper
//! `swift_uuid_string` below). The row id is the stored proposal's id, not its target
//! drawer's id. A propose that returns `Err` reports nothing.
//!
//! Each test drives one cycle through the production sink over an in-memory estate.
//! ALPHA writes dreamed tunnels without proposals or Think events; THETA stores
//! proposals and emits one Think event per stored proposal.
//!
//! Each test holds `serial::capture()` for its whole body. Think events are matched
//! by estate string. Every in-memory store mints a fresh estate UUID, so samples
//! from other tests' estates are never counted here.

use crate::serial;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{EventKind, StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::dreaming_cycle::{
    DreamingDaemon, DreamingPolicy, DreamingSubstrateReader, RecallTraceItem,
    RecallTraceRewardSource, TunnelLink,
};
use neuron_kit::estate_dreaming_sink::EstateDreamingSink;
use neuron_kit::solver_bandit::DreamingTriggerMode;
use substrate_types::NounType;

// ─── Constants ──────────────────────────────────────────────────────────────

/// The sink instant in epoch milliseconds: 2023-11-14T22:13:20.500Z. The half
/// second is the point of the value: a sink that divides in integers before the
/// cast (`(self.now / 1000) as f64`) emits 1_700_000_000.0 and fails the `ts`
/// check, which a whole-second instant would let through. The Swift twin uses a
/// fractional cycle clock (1_800_000_000.5) for the same reason. 1_700_000_000.5
/// is exact in f64 and `SINK_NOW_MS as f64 / 1000.0` rounds to it exactly, so the
/// expected Think `ts` can be compared with `==`.
const SINK_NOW_MS: i64 = 1_700_000_000_500;

/// The same instant as `SINK_NOW_MS`, in epoch seconds, for the cycle clock. It
/// carries the same half second and must stay equal to `SINK_NOW_MS as f64 / 1000.0`.
/// Each test's setup assertion confirms the cycle fires and proposes at this clock.
const CYCLE_NOW_SECS: f64 = 1_700_000_000.5;

/// Caller-owned session id passed through the cycle's audit markers.
const SESSION_ID: &str = "think-emit-test-session";

// ─── Fixtures ───────────────────────────────────────────────────────────────

/// Gates that clear for a fully rewarded pair. Every drawer in the fixture is used,
/// so each pair's evidence reward is 1.0 and its contrastive confidence is about
/// 0.99 at TEMPERATURE 0.2. That clears `min_confidence` 0.7, and one co-recall
/// clears `min_attempts` 1.
fn cycle_policy() -> DreamingPolicy {
    DreamingPolicy {
        min_success_rate: 0.0,
        min_confidence: 0.7,
        min_attempts: 1,
        tick_interval_ms: 30_000,
        // Set to 1 so the event test can pass exactly the threshold as its observation count.
        event_observation_threshold: 1,
        ..DreamingPolicy::default()
    }
}

/// Reader over the three captured drawers. Each id is a used recall trace, so the
/// three pairs (a,b), (a,c), (b,c) each get one co-recall. The dreaming queue holds
/// one window with all three ids. THETA never drains the queue, so it reads only
/// the recall traces.
struct DrawerReader {
    drawer_ids: Vec<String>,
}

impl DreamingSubstrateReader for DrawerReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        self.drawer_ids
            .iter()
            .map(|id| RecallTraceItem { target: id.clone(), used: true })
            .collect()
    }

    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        vec![self.drawer_ids.clone()]
    }

    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        Vec::new()
    }
}

/// Records every sample it receives, in emission order.
#[derive(Default)]
struct ThinkCapture {
    samples: Mutex<Vec<StatSample>>,
}

impl ThinkCapture {
    /// A copy of every sample captured so far.
    fn snapshot(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for ThinkCapture {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// A fresh in-memory estate with one open handle.
fn make_coordinator_and_handle() -> (EstateCoordinator, EstateHandle) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Captures one drawer with `content` at `now` (epoch ms) and returns its row id.
fn capture_drawer(coord: &EstateCoordinator, handle: &EstateHandle, content: &str, now: i64) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "test",
        "no-embedding",
    );
    coord.capture(handle, frame, now).expect("capture").id
}

/// Captures three drawers and returns their row ids. Proposals target a drawer
/// row, so the reader must be built from ids of drawers that exist in the estate.
fn capture_three_drawers(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    vec![
        capture_drawer(coord, handle, "content a", SINK_NOW_MS - 3_000),
        capture_drawer(coord, handle, "content b", SINK_NOW_MS - 2_000),
        capture_drawer(coord, handle, "content c", SINK_NOW_MS - 1_000),
    ]
}

/// The estate UUID as Swift's `UUID.uuidString` renders it: uppercase hex,
/// hyphenated 8-4-4-4-12. Formatted by hand from the bytes, so the expected value
/// does not depend on the `uuid` crate's formatting. Example: the bytes of
/// 6ba7b810-9dad-11d1-80b4-00c04fd430c8 give "6BA7B810-9DAD-11D1-80B4-00C04FD430C8".
fn swift_uuid_string(bytes: [u8; 16]) -> String {
    let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// The Think events for `estate` (the uppercase hyphenated UUID string), in
/// emission order, as (noun type, row id, ts). Events for any other estate are
/// skipped.
fn think_events(samples: &[StatSample], estate: &str) -> Vec<(i64, String, f64)> {
    samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Event { kind: EventKind::Think, noun_type, row_id, estate: event_estate, ts }
                if event_estate.as_str() == estate =>
            {
                Some((*noun_type, row_id.clone(), *ts))
            }
            _ => None,
        })
        .collect()
}

/// Asserts that the captured Think events for this estate match the stored
/// proposals one-to-one: same count, same row ids, `NounType::Proposal`, and the
/// sink instant as the timestamp. `emitted_count` is the cycle report's
/// `proposals_emitted.len()`; the stored proposals must number exactly that, as in
/// the Swift twin's `expectOneThinkPerStoredProposal`. The stored-proposal checks
/// run before the event checks, so an event failure is about the events, not the
/// fixture. The estate string is checked on the raw samples before the counts, so
/// a wrong form is reported with its actual value.
fn assert_think_event_per_stored_proposal(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    emitted_count: usize,
    samples: &[StatSample],
) {
    let estate = swift_uuid_string(handle.estate_uuid);
    let stored: Vec<String> = coord
        .recall_proposals(handle)
        .expect("recall_proposals")
        .into_iter()
        .map(|proposal| proposal.id)
        .collect();
    assert!(!stored.is_empty(), "setup: the cycle must store at least one proposal");
    assert_eq!(
        stored.len(),
        emitted_count,
        "stored proposals must match the cycle report's proposals_emitted count {emitted_count}; \
         got {}",
        stored.len(),
    );

    // Every Think event in the capture must carry the estate string exactly as Swift
    // renders it: 36 characters, uppercase hex, hyphens at 8/13/18/23. The capture
    // holds only this test's sink output, so no event here belongs to another estate.
    // The equality check fails on a lowercase string and prints the actual value.
    for sample in samples {
        if let StatSample::Event { kind: EventKind::Think, row_id, estate: event_estate, .. } = sample {
            assert_eq!(
                event_estate, &estate,
                "Think event for {row_id} must carry the uppercase hyphenated estate UUID \
                 (36 characters, no lowercase hex)"
            );
        }
    }

    let think = think_events(samples, &estate);
    assert_eq!(
        think.len(),
        stored.len(),
        "expected one Think event per stored proposal for estate {estate}: stored {} \
         proposals, captured {} Think events {think:?}",
        stored.len(),
        think.len(),
    );

    let stored_ids: BTreeSet<&str> = stored.iter().map(String::as_str).collect();
    let event_ids: BTreeSet<&str> = think.iter().map(|(_, row_id, _)| row_id.as_str()).collect();
    assert_eq!(
        event_ids, stored_ids,
        "Think row ids must be the stored proposal ids, not their target drawer ids"
    );

    let proposal_noun = NounType::Proposal as i64;
    let sink_ts = SINK_NOW_MS as f64 / 1_000.0;
    for (noun_type, row_id, ts) in &think {
        assert_eq!(
            *noun_type, proposal_noun,
            "Think event for {row_id} must carry NounType::Proposal"
        );
        assert_eq!(*ts, sink_ts, "Think event for {row_id} must carry the sink instant in epoch seconds");
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

/// `DreamingDaemon::pump` on the timer path, through the production sink.
#[test]
fn pump_writes_dreams_without_think() {
    let capture = Arc::new(ThinkCapture::default());
    let _capture_guard = serial::capture(Arc::clone(&capture));
    let (coord, handle) = make_coordinator_and_handle();
    let reader = DrawerReader { drawer_ids: capture_three_drawers(&coord, &handle) };

    let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
    let mut daemon = DreamingDaemon::new(cycle_policy());
    let report = daemon.pump(CYCLE_NOW_SECS, SESSION_ID, &reader, &RecallTraceRewardSource, &mut sink);

    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
    let report = report.expect("setup: pump must run a cycle");
    assert!(report.proposals_emitted.is_empty());
    assert_eq!(report.dreamed_tunnel_pairs.len(), 3);
    assert!(coord.recall_proposals(&handle).unwrap().is_empty());
    let tunnels = coord.all_tunnels(&handle).unwrap();
    assert_eq!(tunnels.len(), 3);
    assert!(tunnels.iter().all(|t| t.is_dreamed() && !t.is_retired()));
    assert!(think_events(&capture.snapshot(), &swift_uuid_string(handle.estate_uuid)).is_empty());
}

/// `DreamingDaemon::pump_on_event` in `Event` trigger mode, through the production sink.
#[test]
fn pump_on_event_writes_dreams_without_think() {
    let capture = Arc::new(ThinkCapture::default());
    let _capture_guard = serial::capture(Arc::clone(&capture));
    let (coord, handle) = make_coordinator_and_handle();
    let reader = DrawerReader { drawer_ids: capture_three_drawers(&coord, &handle) };

    let policy = cycle_policy();
    // Pass exactly the threshold: the event gate is `observation_count >= threshold`.
    let observation_count = policy.event_observation_threshold;
    let mut daemon = DreamingDaemon::new(policy);
    daemon.trigger_mode = DreamingTriggerMode::Event;

    let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
    let report = daemon.pump_on_event(
        observation_count,
        CYCLE_NOW_SECS,
        SESSION_ID,
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );

    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
    let report = report.expect("setup: pump_on_event must run a cycle");
    assert!(report.proposals_emitted.is_empty());
    assert_eq!(report.dreamed_tunnel_pairs.len(), 3);
    assert!(coord.recall_proposals(&handle).unwrap().is_empty());
    let tunnels = coord.all_tunnels(&handle).unwrap();
    assert_eq!(tunnels.len(), 3);
    assert!(tunnels.iter().all(|t| t.is_dreamed() && !t.is_retired()));
    assert!(think_events(&capture.snapshot(), &swift_uuid_string(handle.estate_uuid)).is_empty());
}

/// `DreamingDaemon::run_theta_cycle`, through the production sink.
#[test]
fn theta_cycle_emits_think_per_proposal_with_stored_id() {
    let capture = Arc::new(ThinkCapture::default());
    let _capture_guard = serial::capture(Arc::clone(&capture));
    let (coord, handle) = make_coordinator_and_handle();
    let reader = DrawerReader { drawer_ids: capture_three_drawers(&coord, &handle) };

    let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
    let mut daemon = DreamingDaemon::new(cycle_policy());
    let report = daemon.run_theta_cycle(CYCLE_NOW_SECS, &reader, &mut sink);

    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
    let report = report.expect("setup: run_theta_cycle must run a cycle");
    assert!(
        !report.proposals_emitted.is_empty(),
        "setup: run_theta_cycle must run a cycle that proposes"
    );
    assert_think_event_per_stored_proposal(
        &coord,
        &handle,
        report.proposals_emitted.len(),
        &capture.snapshot(),
    );
}

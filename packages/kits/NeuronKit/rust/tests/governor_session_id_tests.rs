// codechi:test rit
//! Governor-minted dream-cycle session id (contract §A, vector V6).
//!
//! The governor is the outermost seam where a real identity is minted. It
//! takes the id from an injected source, `with_session_id_source`, which
//! mirrors `with_clock`. Every dreaming call in `tick` asks the source for one
//! id. That id is the one the cycle hands to the estate as its bracket marker.
//!
//! This test drives a REM-ALPHA fire through `tick` using the same fixture as
//! `dreaming_alpha_gate_tests.rs` §1 (pending queue + timer due). It then reads
//! the `dreamStart` and `dreamEnd` audit markers back from the estate and checks
//! that they carry the source's first id, `gov-1`, and not a UUID.
//!
//! Infrastructure mirrors `dreaming_alpha_gate_tests.rs`. The helpers are
//! reproduced in this file, so it does not depend on another file's fixtures.
//! Every file under `tests/` is a module of the one test program in `main.rs`.
//!
//! F1 (governor Think count): one governor tick that fires a dreaming pump writes
//! exactly one Think event per proposal the cycle stored. The governor must not
//! emit a second Think on top of the sink's own emission.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use intellectus_lib::{EventKind, StatSample, StatsSink};
use substrate_types::NounType;
use uuid::Uuid;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::dreaming_cycle::{DreamingPolicy, DreamingPolicyStore};
use neuron_kit::estate_manifest_policy_store::EstateManifestDreamingPolicyStore;

/// Shared estate setup: one in-memory DrawerStore, opened into the coordinator.
/// Returns the coordinator, the handle, and the raw store. The test reads
/// audit markers from the store after the tick.
fn make_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle, Arc<dyn LocusDrawerStore>) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("InMemoryDrawerStore::new"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("gov-session-test"), 0, 100)
        .expect("coord.open");
    (Arc::new(Mutex::new(coord)), handle, store)
}

/// Capture one drawer into the estate through the coordinator.
fn capture_drawer(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    content: &str,
    now: i64,
) {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "gov-session-test",
        "no-embedding",
    );
    let c = coord.lock().unwrap();
    c.capture(handle, frame, now).expect("capture");
}

/// Fire one external-origin scored recall, which enqueues a DreamingItem for
/// the co-surfaced set. Only external-origin recall enqueues, so an internal
/// recall would leave the queue empty and the ALPHA gate would not fire.
fn fire_external_recall(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    now: i64,
) {
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    );
    let c = coord.lock().unwrap();
    c.recall_scored(handle, req, now).expect("recall_scored");
}

/// Governor configured for deterministic tests: topology and pool-reduce
/// duties are disabled (cadence `u64::MAX`, no sink), and the pool paths point
/// at paths that never exist, so the tick is purely dreaming and maintenance.
fn make_governor(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
) -> AutonomicGovernor {
    let pool_dir = std::path::PathBuf::from("/tmp/gov-session-test-pool-NONEXISTENT");
    let pool_table = std::path::PathBuf::from("/tmp/gov-session-test-table-NONEXISTENT.bin");
    AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        pool_dir,
        pool_table,
    )
}

/// `SystemTime` at epoch + `secs` seconds. Feeds deterministic `now` into
/// governor ticks without reading the wall clock.
fn epoch_plus_secs(secs: u64) -> std::time::SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

/// V6: a REM-ALPHA fire driven through `tick` writes its `dreamStart` and
/// `dreamEnd` markers with the id the injected source returned on its first
/// call, `gov-1`. Both markers carry the same id, and the id is not a UUID.
///
/// Setup matches `dreaming_alpha_gate_tests.rs` §1: two drawers captured, one
/// external recall enqueues one item, and the tick at 31 s is past the 30 s
/// timer. `dreaming_fired` is asserted first, so a failure there reports the
/// harness and not the session id.
#[test]
fn v6_alpha_fire_through_tick_marks_cycle_with_source_id() {
    let _guard = crate::serial::shared();
    let (coord, handle, store) = make_estate();

    let t0: i64 = 1_000_000;
    capture_drawer(&coord, &handle, "REM-ALPHA content A", t0);
    capture_drawer(&coord, &handle, "REM-ALPHA content B", t0);
    fire_external_recall(&coord, &handle, t0);

    // The source hands out "gov-1", "gov-2", … in call order. The counter is
    // shared so the test could inspect it, though this test reads only the
    // markers.
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_in_source = Arc::clone(&calls);
    let source: Arc<dyn Fn() -> String + Send + Sync> = Arc::new(move || {
        let n = calls_in_source.fetch_add(1, Ordering::SeqCst) + 1;
        format!("gov-{n}")
    });

    let mut gov = make_governor(Arc::clone(&coord), handle.clone())
        .with_session_id_source(source);

    let report = gov.tick(epoch_plus_secs(31));
    assert!(
        report.dreaming_fired,
        "setup: pending item + timer due must fire REM-ALPHA through tick",
    );

    // Read the bracket markers back. Filter on the marker verbs so unrelated
    // audit rows from capture and recall do not enter the comparison. The
    // audit log iterates in HLC order, so start precedes end.
    let events = store.audit_events(None, 1_000).expect("audit_events read");
    let markers: Vec<(String, String)> = events
        .iter()
        .filter(|e| matches!(e.verb.as_str(), "dreamStart" | "dreamEnd"))
        .map(|e| (e.verb.clone(), e.reason.clone().unwrap_or_default()))
        .collect();

    assert_eq!(
        markers,
        vec![
            ("dreamStart".to_string(), "session=gov-1".to_string()),
            ("dreamEnd".to_string(), "session=gov-1".to_string()),
        ],
        "the tick's dreaming fire must write both brackets with the source's first id",
    );
}

/// Dreaming policy whose gates pass for one co-surfaced pair, so the cycle stores a
/// proposal. Same values as the lenient policy in governor_injected_clock_tests.rs.
fn lenient_dreaming_policy() -> DreamingPolicy {
    DreamingPolicy {
        min_success_rate: 0.0,
        min_confidence: 0.0,
        min_attempts: 1,
        tick_interval_ms: 30_000,
        event_observation_threshold: 1,
        ..DreamingPolicy::default()
    }
}

/// Records every sample it receives, in emission order.
#[derive(Default)]
struct ThinkCapture {
    samples: Mutex<Vec<StatSample>>,
}

impl StatsSink for ThinkCapture {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// F1: an ALPHA governor tick writes a dreamed tunnel but no proposal or Think.
/// Holds `serial::capture` while inspecting the process-wide Intellectus sink.
/// Two drawers and three recalls fall in the tick's [1 s, 31 s] reader window.
#[test]
fn f1_governor_tick_writes_dream_without_think() {
    let capture = Arc::new(ThinkCapture::default());
    let _guard = crate::serial::capture(Arc::clone(&capture));
    let (coord, handle, _) = make_estate();

    // Recalls are stamped in milliseconds, and the governor's reader window is
    // [tick - 30 s, tick]. The tick runs at 31 s, so recalls at 30 s fall inside it.
    let capture_ms: i64 = 1_000;
    let recall_ms: i64 = 30_000;
    capture_drawer(&coord, &handle, "REM-ALPHA content A", capture_ms);
    capture_drawer(&coord, &handle, "REM-ALPHA content B", capture_ms);
    // Three co-recalls reach the attempts count the cycle needs.
    for i in 0..3 {
        fire_external_recall(&coord, &handle, recall_ms + i);
    }

    // The governor reads its dreaming policy once, at construction, from the estate
    // manifest. The lenient policy lets the pair clear the confidence and success gates
    // without reward traces.
    let mut policy_store = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle.clone());
    policy_store.save_policy(lenient_dreaming_policy());

    let mut gov = make_governor(Arc::clone(&coord), handle.clone());
    let report = gov.tick(epoch_plus_secs(31));
    assert!(
        report.dreaming_fired,
        "setup: pending item + timer due must fire the dreaming pump through tick",
    );

    let stored: Vec<String> = coord
        .lock()
        .unwrap()
        .recall_proposals(&handle)
        .expect("recall_proposals")
        .into_iter()
        .map(|proposal| proposal.id)
        .collect();
    assert!(stored.is_empty());
    let tunnels = coord.lock().unwrap().all_tunnels(&handle).unwrap();
    assert_eq!(tunnels.len(), 1);
    assert!(tunnels[0].is_dreamed());
    assert!(!tunnels[0].is_retired());

    // Think events carry the uppercase hyphenated estate id (S-57), as Swift's uuidString.
    let estate = Uuid::from_bytes(handle.estate_uuid).to_string().to_uppercase();
    let samples = capture.samples.lock().unwrap().clone();
    let mut think_rows: Vec<String> = samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Event { kind: EventKind::Think, noun_type, row_id, estate: event_estate, .. }
                if event_estate.as_str() == estate.as_str()
                    && *noun_type == NounType::Proposal as i64 =>
            {
                Some(row_id.clone())
            }
            _ => None,
        })
        .collect();

    let mut stored_sorted = stored.clone();
    stored_sorted.sort();
    think_rows.sort();
    assert_eq!(
        think_rows.len(),
        stored.len(),
        "F1: a tick must emit one Think per stored proposal; a second Think from the governor \
         loop would exceed the stored count. stored={stored_sorted:?} think_rows={think_rows:?}",
    );
    assert_eq!(
        think_rows,
        stored_sorted,
        "F1: each Think row id must be a stored proposal id, one to one",
    );
}

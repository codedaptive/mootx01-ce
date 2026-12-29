// codechi:test rit
//! The estate id as text in NeuronKit telemetry and storage.
//!
//! The estate id is the uppercase hyphenated UUID, the form Swift's `uuidString`
//! renders. It is the `estate` tag of every `centrality.score` and `community.assignment`
//! sample, and it is the estate id the topology sink receives as its persisted storage
//! key. Telemetry and storage name an estate by the same string.
//!
//! Two governor duties reach the SubstrateML emitters:
//! - the graph-centrality producer, on its 600 s cadence, emits `centrality.score`;
//! - the topology snapshot duty, on its own cadence, runs `graph_topology`, which emits
//!   `centrality.score` (eigenvalue centrality) and `community.assignment` (Louvain).
//!
//! The first test isolates the producer: topology is off. The second isolates the
//! topology duty. After its first tick the producer is cadence-gated, so the
//! `centrality.score` samples of the second tick come from the topology duty alone.
//!
//! Each test holds `serial::capture()` for its whole body, so the process-wide
//! Intellectus sink sees only this test's governor samples.

use crate::serial;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::governor_topology_sink::GovernorTopologySink;
use uuid::Uuid;

/// The governor's clock, in epoch seconds: 2023-11-14T22:13:20Z. Each tick passes its
/// own `now` explicitly, so this value only answers the `with_clock` seam.
const CLOCK_SECS: u64 = 1_700_000_000;

/// Records every sample the capture receives, in emission order.
#[derive(Default)]
struct MetricCapture {
    samples: Mutex<Vec<StatSample>>,
}

impl MetricCapture {
    /// A copy of every sample captured so far.
    fn snapshot(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for MetricCapture {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// Topology sink that records every estate id the governor hands it, in call order.
/// Monitoring is always on, so each due topology cadence runs the duty.
struct RecordingTopologySink {
    estate_ids: Arc<Mutex<Vec<String>>>,
}

impl RecordingTopologySink {
    fn record(&self, estate_id: &str) {
        self.estate_ids.lock().unwrap().push(estate_id.to_string());
    }
}

impl GovernorTopologySink for RecordingTopologySink {
    fn write_topology_snapshot(
        &self,
        estate_id: &str,
        _now_epoch_secs: f64,
        _payload: &str,
        _fingerprint: &str,
    ) -> Result<(), String> {
        self.record(estate_id);
        Ok(())
    }

    fn load_topology_fingerprint(&self, estate_id: &str) -> Option<String> {
        self.record(estate_id);
        None
    }

    fn load_topology_snapshot(&self, estate_id: &str) -> Option<String> {
        self.record(estate_id);
        None
    }

    fn is_monitoring_enabled(&self) -> bool {
        true
    }
}

/// An in-memory estate with one open handle, shared with the governor.
struct Estate {
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    store: Arc<dyn LocusDrawerStore>,
}

/// A fresh in-memory estate. Every in-memory store mints its own estate UUID, so the
/// expected tag is always read from `handle.estate_uuid`.
fn open_estate() -> Estate {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("InMemoryDrawerStore::new"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("centrality-tag-test"), 0, 100)
        .expect("coord.open");
    Estate {
        coord: Arc::new(Mutex::new(coord)),
        handle,
        store,
    }
}

/// Captures one drawer at `now_ms` (epoch milliseconds) and returns its id. The
/// coordinator lock is held only for the capture, so the governor's own lock use never
/// contends with it.
fn capture_one(estate: &Estate, content: &str, now_ms: i64) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "centrality-tag-test",
        "no-embedding",
    );
    let c = estate.coord.lock().unwrap();
    c.capture(&estate.handle, frame, now_ms).expect("capture").id
}

/// Files an active KG fact on `drawer_id` under the subject `shared-subject`. Two drawers
/// filed under one subject share a KG-fact bond. Louvain runs on tunnel and KG-fact
/// edges only (lattice overlays stay out of the adjacency), so that bond is what gives
/// the topology graph an edge for `community.assignment` to report.
fn file_shared_subject_fact(estate: &Estate, index: usize, drawer_id: &str) {
    let fact = KGFact::new(
        format!("centrality-tag-fact-{index}"),
        "shared-subject".to_string(),
        "relates-to".to_string(),
        "object".to_string(),
        drawer_id.to_string(),
        1_700_000_000_000,
    );
    estate.store.add_kg_fact(&fact).expect("add_kg_fact");
}

/// A governor over `estate` with the given topology cadence and sink. The pool-reduce
/// cadence is `u64::MAX`, so the reducer runs once, on the first tick. Its paths do not
/// exist, and the reducer treats an absent pool as a no-op.
fn governor(
    estate: &Estate,
    topology_cadence_ms: u64,
    topology_sink: Option<Box<dyn GovernorTopologySink>>,
) -> AutonomicGovernor {
    let pool_dir = PathBuf::from("/tmp/governor-estate-tag-test-pool-NONEXISTENT");
    let pool_table = PathBuf::from("/tmp/governor-estate-tag-test-table-NONEXISTENT.bin");
    AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&estate.coord),
        estate.handle.clone(),
        topology_cadence_ms,
        topology_sink,
        u64::MAX,
        pool_dir,
        pool_table,
    )
    .with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(CLOCK_SECS)))
}

/// The `estate` tag of every sample named `metric`, in emission order. `None` means the
/// sample carries no `estate` tag at all.
fn metric_estate_tags(samples: &[StatSample], metric: &str) -> Vec<Option<String>> {
    samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, tags, .. } if name == metric => {
                Some(tags.get("estate").cloned())
            }
            _ => None,
        })
        .collect()
}

/// The graph-centrality producer's `centrality.score` carries the uppercase hyphenated
/// estate UUID. Topology is off (no sink, cadence `u64::MAX`), so the producer is the
/// only source. The first tick always fires the producer, and one live drawer gives it
/// a graph to score.
#[test]
fn centrality_producer_tags_score_with_uppercase_estate_uuid() {
    let sink = Arc::new(MetricCapture::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    capture_one(&estate, "content A", 1_000_000);
    let expected = Uuid::from_bytes(estate.handle.estate_uuid).to_string().to_uppercase();

    let mut gov = governor(&estate, u64::MAX, None);
    let report = gov.tick(UNIX_EPOCH + Duration::from_secs(CLOCK_SECS));
    let samples = sink.snapshot();
    drop(_guard);

    assert!(
        report.graph_centrality_fired,
        "setup: the first tick must fire the graph-centrality producer"
    );
    let tags = metric_estate_tags(&samples, "centrality.score");
    assert!(
        !tags.is_empty(),
        "setup: the centrality producer must emit centrality.score for one live drawer"
    );
    for tag in &tags {
        assert_eq!(
            tag.as_deref(),
            Some(expected.as_str()),
            "centrality.score estate tag must be the uppercase hyphenated estate UUID \
             (36 characters, no lowercase hex)"
        );
    }
}

/// The topology duty's telemetry and its storage key are one id: the uppercase
/// hyphenated estate UUID. Its `centrality.score` and `community.assignment` samples
/// carry that id in their `estate` tag, and the topology sink receives it as the
/// persisted storage key.
///
/// Tick 1 runs the topology duty over one drawer, which has no edges, so Louvain emits
/// nothing. Tick 2 files a second drawer, and a KG fact on each drawer under one shared
/// subject. The fingerprint changes, the topology duty recomputes, and the graph has an
/// edge, so Louvain emits `community.assignment`. The producer stays cadence-gated at
/// 600 s, so the `centrality.score` samples of tick 2 come from the topology duty alone.
#[test]
fn topology_duty_tags_and_storage_key_are_uppercase_estate_uuid() {
    let sink = Arc::new(MetricCapture::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    let drawer_a = capture_one(&estate, "content A", 1_000_000);

    let storage_ids: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let topology = RecordingTopologySink { estate_ids: Arc::clone(&storage_ids) };
    let mut gov = governor(&estate, 0, Some(Box::new(topology)));
    gov.set_topology_window_ms(0);
    let expected = Uuid::from_bytes(estate.handle.estate_uuid).to_string().to_uppercase();

    gov.tick(UNIX_EPOCH + Duration::from_secs(CLOCK_SECS));
    let tick_one_end = sink.snapshot().len();

    let drawer_b = capture_one(&estate, "content B", 1_000_100);
    file_shared_subject_fact(&estate, 0, &drawer_a);
    file_shared_subject_fact(&estate, 1, &drawer_b);
    gov.tick(UNIX_EPOCH + Duration::from_secs(CLOCK_SECS + 2));
    let samples = sink.snapshot();
    let recorded_ids = storage_ids.lock().unwrap().clone();
    drop(_guard);

    let tick_two = &samples[tick_one_end..];
    assert!(
        !recorded_ids.is_empty(),
        "setup: the topology sink must receive the estate id"
    );
    assert!(
        !metric_estate_tags(tick_two, "centrality.score").is_empty(),
        "setup: the topology duty must recompute on tick 2 and emit centrality.score, \
         since the producer is cadence-gated off on that tick"
    );
    assert!(
        !metric_estate_tags(tick_two, "community.assignment").is_empty(),
        "setup: the topology duty must run Louvain on tick 2 and emit community.assignment, \
         which needs the shared-subject KG facts to give the graph an edge"
    );

    for tag in metric_estate_tags(&samples, "centrality.score") {
        assert_eq!(
            tag.as_deref(),
            Some(expected.as_str()),
            "centrality.score estate tag must be the uppercase hyphenated estate UUID \
             (36 characters, no lowercase hex)"
        );
    }
    for tag in metric_estate_tags(&samples, "community.assignment") {
        assert_eq!(
            tag.as_deref(),
            Some(expected.as_str()),
            "community.assignment estate tag must be the uppercase hyphenated estate UUID \
             (36 characters, no lowercase hex)"
        );
    }

    // The storage key is the same uppercase hyphenated string as the telemetry tags.
    for id in &recorded_ids {
        assert_eq!(
            id, &expected,
            "the topology sink's estate id is the persisted storage key, and it is the \
             uppercase hyphenated estate UUID (36 characters, no lowercase hex)"
        );
    }
}

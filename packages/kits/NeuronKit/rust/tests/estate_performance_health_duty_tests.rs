// codechi:test rit
//! Production `EstatePerformanceHealthDuty` parity with the Swift adapter.
//! The governor wiring that installs and runs the duty is pinned separately
//! in `governor_health_duty_wiring_tests.rs`; these vectors exercise the
//! adapter directly.
//!
//! Both adapters page the estate audit log from a watermark, derive INGEST
//! and CYCLE timing samples with `deriveTimings` / `derive_timings`, and emit
//! eleven `neuronkit.perf_health.*` metrics through Intellectus for a nonempty
//! window. The Rust adapter implements `PerformanceHealthDuty`. These vectors
//! pin its metrics, paging, watermark, empty-window and timestamp behaviour
//! to Swift `EstatePerformanceHealthDuty`.
//!
//! The production adapter takes the GLK coordinator and estate handle;
//! its trait implementation supplies the health-duty entry point:
//!
//! ```text
//! neuron_kit::estate_performance_health_duty::EstatePerformanceHealthDuty
//!     pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) -> Self
//! impl neuron_kit::maintenance_cycle::PerformanceHealthDuty for it
//! ```
//!
//! The governor releases its coordinator and maintenance guards before running the duty,
//! allowing audit reads through the coordinator without recursive locking.
//!
//! Metric values and the `estate` tag follow the Swift anchors. Swift's tag is
//! `handle.estateUUID.uuidString`, which is uppercase hyphenated.
//!
//! Health-duty metrics use `serial::capture()` to isolate the process-global
//! Intellectus sink; the paging fixture's setup holds `serial::shared()`.

use crate::serial;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::estate_performance_health_duty::EstatePerformanceHealthDuty;
use neuron_kit::maintenance_cycle::PerformanceHealthDuty;

// ─── Intellectus capture ────────────────────────────────────────────────────

/// Records every sample it receives.
#[derive(Default)]
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// One `neuronkit.perf_health.*` metric pulled out of a captured sample.
#[derive(Clone, Debug)]
struct PerfMetric {
    name: String,
    value: f64,
    tags: HashMap<String, String>,
    ts: f64,
}

/// Every `neuronkit.perf_health.*` metric captured so far, in emission order.
fn perf_metrics(sink: &CapturingSink) -> Vec<PerfMetric> {
    sink.samples
        .lock()
        .unwrap()
        .iter()
        .filter_map(|s| match s {
            StatSample::Metric { name, value, tags, ts }
                if name.starts_with("neuronkit.perf_health.") =>
            {
                Some(PerfMetric {
                    name: name.clone(),
                    value: *value,
                    tags: tags.clone(),
                    ts: *ts,
                })
            }
            _ => None,
        })
        .collect()
}

/// Name-to-value map over `metrics`. Panics if any name appears twice, because
/// Swift emits each perf-health metric exactly once per call.
fn value_map(metrics: &[PerfMetric]) -> BTreeMap<String, f64> {
    let mut map = BTreeMap::new();
    for m in metrics {
        assert!(
            map.insert(m.name.clone(), m.value).is_none(),
            "metric {} was emitted more than once",
            m.name
        );
    }
    map
}

// ─── Estate fixture ─────────────────────────────────────────────────────────

struct Estate {
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    store: Arc<dyn LocusDrawerStore>,
}

/// A fresh in-memory estate with an empty audit log.
fn open_estate() -> Estate {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("InMemoryDrawerStore::new"));
    open_estate_with_store(store)
}

/// Opens the coordinator over a caller-selected LocusKit storage backend.
fn open_estate_with_store(store: Arc<dyn LocusDrawerStore>) -> Estate {
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("perf-health-test"), 0, 100)
        .expect("coord.open");
    Estate {
        coord: Arc::new(Mutex::new(coord)),
        handle,
        store,
    }
}

/// Captures one drawer at `now` (epoch ms) and returns its id. The audit
/// `capture` row carries `now` as its HLC physical time.
fn capture_at(estate: &Estate, content: &str, now: i64) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "perf-health-test",
        "no-embedding",
    );
    let c = estate.coord.lock().unwrap();
    c.capture(&estate.handle, frame, now).expect("capture").id
}

/// Writes an `encodeComplete` marker for one drawer, `rows=1`, at `at` (epoch ms).
fn encode_at(estate: &Estate, drawer_id: &str, at: i64) {
    estate
        .store
        .append_encode_complete_marker(drawer_id, 1, "unit-1", at)
        .expect("encodeComplete marker");
}

/// Writes a `reindexComplete` marker at `at` (epoch ms).
fn reindex_at(estate: &Estate, at: i64) {
    estate
        .store
        .append_reindex_complete_marker(1, "unit-1", at)
        .expect("reindexComplete marker");
}

/// Writes a `dreamEnd` marker at `at` (epoch ms).
fn dream_end_at(estate: &Estate, at: i64) {
    estate
        .store
        .append_dream_cycle_marker("dreamEnd", "unit-1", at)
        .expect("dreamEnd marker");
}

/// Swift `UUID.uuidString`: uppercase, hyphenated 8-4-4-4-12. The duty tags
/// every metric with this value.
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

/// The standard window: two single-row ingests (deltas 40 and 50), one reindex
/// at 1_000_200, one dreamEnd at 1_000_300. Returns the last event time.
///
/// Captures at 1_000_000 and 1_000_100 pair with encodes at 1_000_040 and
/// 1_000_150. Their novel-term deltas are 200 and 100, and their dreamt deltas
/// are 300 and 200.
///
/// Each encode marker is written right after its own capture, in time order.
/// The store stamps audit events with a monotonic hybrid logical clock, so a
/// marker written with an `at` earlier than an event already in the log would be
/// stamped at the log's latest time, not at `at`, and the measured delta would
/// no longer match the fixture.
const WINDOW_LAST_EVENT_MS: i64 = 1_000_300;

fn build_standard_window(estate: &Estate) {
    let a = capture_at(estate, "content A", 1_000_000);
    encode_at(estate, &a, 1_000_040);
    let b = capture_at(estate, "content B", 1_000_100);
    encode_at(estate, &b, 1_000_150);
    reindex_at(estate, 1_000_200);
    dream_end_at(estate, WINDOW_LAST_EVENT_MS);
}

/// The eleven metrics the standard window must produce, with the values
/// derived by hand from the fixture above.
///
/// - ingest: [40, 50]. Nearest rank gives p50 = 40, p95 = 50.
/// - cycle_vector equals ingest.
/// - cycle_novel: [100, 200]. p50 = 100, p95 = 200, unbounded = 0.
/// - cycle_dreamt: [200, 300]. p50 = 200, p95 = 300, unbounded = 0.
/// - ingest_sample_count = 2.
fn standard_window_expected() -> BTreeMap<String, f64> {
    [
        ("neuronkit.perf_health.ingest_p50_ms", 40.0),
        ("neuronkit.perf_health.ingest_p95_ms", 50.0),
        ("neuronkit.perf_health.cycle_vector_p50_ms", 40.0),
        ("neuronkit.perf_health.cycle_vector_p95_ms", 50.0),
        ("neuronkit.perf_health.cycle_novel_p50_ms", 100.0),
        ("neuronkit.perf_health.cycle_novel_p95_ms", 200.0),
        ("neuronkit.perf_health.cycle_novel_unbounded", 0.0),
        ("neuronkit.perf_health.cycle_dreamt_p50_ms", 200.0),
        ("neuronkit.perf_health.cycle_dreamt_p95_ms", 300.0),
        ("neuronkit.perf_health.cycle_dreamt_unbounded", 0.0),
        ("neuronkit.perf_health.ingest_sample_count", 2.0),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

/// A fresh duty over `estate`, bound to the estate's own uuid.
fn duty_for(estate: &Estate) -> EstatePerformanceHealthDuty {
    EstatePerformanceHealthDuty::new(Arc::clone(&estate.coord), estate.handle)
}

// ─── Vectors ────────────────────────────────────────────────────────────────

/// Full window: all eleven metrics appear once with the hand-derived values
/// from `standard_window_expected`.
#[test]
fn full_window_emits_all_eleven_perf_health_metrics_with_expected_values() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    build_standard_window(&estate);

    let mut duty = duty_for(&estate);
    duty.run_health_duty(0, 1_700_000_000.0)
        .expect("run_health_duty over the standard window");

    let got = value_map(&perf_metrics(&sink));
    drop(_guard);
    assert_eq!(got, standard_window_expected());
}

/// Returns the last consumed event's HLC physical time when the log has new
/// events. Swift `derivation.watermarkMs` is the maximum physical time seen.
#[test]
fn returns_last_consumed_event_time_as_new_watermark() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(sink);
    let estate = open_estate();
    build_standard_window(&estate);

    let mut duty = duty_for(&estate);
    let new_watermark = duty
        .run_health_duty(0, 1_700_000_000.0)
        .expect("run_health_duty");
    drop(_guard);

    assert_eq!(new_watermark, WINDOW_LAST_EVENT_MS);
}

/// Empty log: the duty emits nothing and returns the watermark it was given.
/// Swift returns early (`guard !allEvents.isEmpty`) before any emission, so a
/// fresh estate produces no perf-health rows at all. The order's note that an
/// empty log "emits zeros" conflicts with the Swift source. This vector follows
/// the source.
#[test]
fn empty_log_emits_nothing_and_returns_input_watermark() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();

    let mut duty = duty_for(&estate);
    let new_watermark = duty
        .run_health_duty(5_000, 1_700_000_000.0)
        .expect("run_health_duty on an empty log");
    let metrics = perf_metrics(&sink);
    drop(_guard);

    assert_eq!(new_watermark, 5_000, "an empty log must return the input watermark");
    assert!(
        metrics.is_empty(),
        "an empty log must emit no perf-health metrics, got {:?}",
        metrics.iter().map(|m| m.name.as_str()).collect::<Vec<_>>()
    );
}

/// Nearest-rank percentile, not interpolated. Four ingests with deltas
/// 10, 20, 30, 40 give p50 = the second value, 20 (interpolation would give 25),
/// and p95 = the fourth value, 40.
#[test]
fn percentiles_use_nearest_rank_not_interpolation() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    for (i, delta) in [10_i64, 20, 30, 40].into_iter().enumerate() {
        let at = 1_000_000 + (i as i64) * 1_000;
        let id = capture_at(&estate, &format!("row {i}"), at);
        encode_at(&estate, &id, at + delta);
    }

    let mut duty = duty_for(&estate);
    duty.run_health_duty(0, 1_700_000_000.0)
        .expect("run_health_duty");
    let got = value_map(&perf_metrics(&sink));
    drop(_guard);

    assert_eq!(got["neuronkit.perf_health.ingest_p50_ms"], 20.0, "nearest-rank p50 of [10,20,30,40]");
    assert_eq!(got["neuronkit.perf_health.ingest_p95_ms"], 40.0, "nearest-rank p95 of [10,20,30,40]");
    assert_eq!(got["neuronkit.perf_health.ingest_sample_count"], 4.0);
}

/// Exactly-once across calls. The first call consumes the standard window and
/// returns its last event time W. A second call from W must measure only the
/// new capture, not the two earlier rows again.
#[test]
fn second_call_from_watermark_measures_only_new_rows() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    build_standard_window(&estate);

    let mut duty = duty_for(&estate);
    let w = duty
        .run_health_duty(0, 1_700_000_000.0)
        .expect("first call");

    let c = capture_at(&estate, "content C", 1_000_400);
    encode_at(&estate, &c, 1_000_460);

    // Clear the first call's samples so the second call's output is isolated.
    sink.samples.lock().unwrap().clear();
    let new_watermark = duty
        .run_health_duty(w, 1_700_086_400.0)
        .expect("second call");
    let got = value_map(&perf_metrics(&sink));
    drop(_guard);

    assert_eq!(new_watermark, 1_000_460, "the watermark advances to the new encode's time");
    assert_eq!(
        got["neuronkit.perf_health.ingest_sample_count"],
        1.0,
        "only the row captured after the watermark may be measured"
    );
    assert_eq!(got["neuronkit.perf_health.ingest_p50_ms"], 60.0);
    assert_eq!(
        got["neuronkit.perf_health.cycle_novel_unbounded"],
        1.0,
        "the new capture has no reindex after it, so it is unbounded"
    );
}

/// Paging. The duty reads pages of 2 000 events, so 2 001 captures take two
/// pages. A duty that read only the first page would count 2 000 unbounded
/// novel rows, not 2 001.
// slow: crosses the production PAGE_SIZE (2000); 2001 events through capture_batch
#[test]
fn reads_past_the_first_page_of_2000_events() {
    let estate = {
        let _guard = serial::shared();
        // The in-memory store's per-capture cost makes 2,001 captures slow;
        // SQLite :memory: keeps the same rows with fast fixture setup.
        let store = SqliteDrawerStore::from_path(":memory:", 0, None, 1.0)
            .expect("SqliteDrawerStore::from_path");
        let estate = open_estate_with_store(Arc::new(store));
        let frames = (0..2_001_i64)
            .map(|i| {
                let mut frame = CaptureFrame::new(
                    format!("bulk row {i}"),
                    CaptureChannel::Typed,
                    "test-room",
                    LatticeAnchor::udc("000"),
                    "perf-health-test",
                    "no-embedding",
                );
                frame.capture_date = Some(1_000_000 + i);
                frame
            })
            .collect();
        {
            let coord = estate.coord.lock().unwrap();
            let locus = coord.estate_for(&estate.handle).expect("estate_for");
            // Bulk capture writes the same per-row audit events and HLC times
            // without a full Merkle rollup after each of the 2,001 captures.
            locus.capture_batch(frames, 1_000_000).expect("capture_batch");
            // Roll up at the last capture's second (1_002_000 ms = 1_002 s).
            locus.rollup_all_merkle_roots(1_002).expect("rollup");
        }
        estate
    };
    // Only the health-duty read needs the capturing sink; fixture construction
    // shares access with other emit-only tests instead of blocking them.
    let mut duty = duty_for(&estate);
    let sink = {
        let sink = Arc::new(CapturingSink::default());
        let _guard = serial::capture(Arc::clone(&sink));
        duty.run_health_duty(0, 1_700_000_000.0)
            .expect("run_health_duty over 2001 captures");
        drop(_guard);
        sink
    };
    let got = value_map(&perf_metrics(&sink));

    assert_eq!(
        got["neuronkit.perf_health.cycle_novel_unbounded"],
        2_001.0,
        "every capture across both pages must be counted"
    );
    assert_eq!(got["neuronkit.perf_health.cycle_dreamt_unbounded"], 2_001.0);
    assert_eq!(got["neuronkit.perf_health.ingest_sample_count"], 0.0);
}

/// `ts` is the caller's `now` in epoch seconds. Every metric carries exactly
/// that value, not a wall-clock reading. Swift passes
/// `now.timeIntervalSince1970`, and the Rust trait takes `now_epoch_secs: f64`.
#[test]
fn every_metric_ts_is_the_callers_now_in_epoch_seconds() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    build_standard_window(&estate);

    let now = 1_700_000_000.25_f64;
    let mut duty = duty_for(&estate);
    duty.run_health_duty(0, now).expect("run_health_duty");
    let metrics = perf_metrics(&sink);
    drop(_guard);

    assert!(!metrics.is_empty(), "setup: the standard window must emit metrics");
    for m in &metrics {
        assert_eq!(m.ts, now, "metric {} must carry the caller's now", m.name);
    }
}

/// Every metric carries the single tag `estate` set to the Swift-formatted
/// estate uuid (uppercase, hyphenated). Swift tags each metric with
/// `handle.estateUUID.uuidString`.
#[test]
fn every_metric_is_tagged_with_the_estate_uuid_in_swift_format() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    build_standard_window(&estate);

    let mut duty = duty_for(&estate);
    duty.run_health_duty(0, 1_700_000_000.0).expect("run_health_duty");
    let metrics = perf_metrics(&sink);
    drop(_guard);

    let expected_tag = swift_uuid_string(estate.handle.estate_uuid);
    assert!(!metrics.is_empty(), "setup: the standard window must emit metrics");
    for m in &metrics {
        assert_eq!(m.tags.len(), 1, "metric {} must carry exactly one tag", m.name);
        assert_eq!(
            m.tags.get("estate").map(String::as_str),
            Some(expected_tag.as_str()),
            "metric {} must be tagged estate=<Swift uuidString>",
            m.name
        );
    }
}


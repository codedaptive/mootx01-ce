// codechi:test rit
//! governor_gc_sweep_tests.rs — AutonomicGovernor GC sweep: cadence and the K-327
//! signals-row sweep.
//!
//! Success criteria:
//!   1. First tick always fires the GC sweep (last_gc_sweep_secs is None at startup).
//!   2. Second tick does NOT fire when the interval hasn't elapsed (large interval).
//!   3. gcSweepIntervalMs = 0 causes sweep to fire on every tick.
//!   4. (K-327) A tick whose GC sweep runs with a standing-signals lane minted returns
//!      a claimed, unreplied "signals" row to new.
//!
//! Tests 1-3 use an InMemory estate and verify GovernorReport.gc_sweep_fired (the
//! cadence gate in tick()). Test 4 uses an SQLite estate in a scratch directory,
//! because the lane's sweep acts only on a lane with a queue sibling and a drain lease.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{
    SchedulerConcurrencyPolicy, SchedulerResourceCostEstimate, SchedulerSignalContext,
    SchedulerSignalEmission, SchedulerSignalSpec, SchedulerSignalTrigger,
};
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{SqliteStorage, Storage};
use queuekit::{
    Job, JobId, PersistenceKitBackend, QueueBackend, QueueKit, StreamId, HLC,
};
use uuid::Uuid;

use neuron_kit::autonomic_governor::AutonomicGovernor;

use crate::governor_graph_analytics_support::make_coordinator_and_handle;

fn make_governor_with_gc_cadence(gc_cadence_ms: u64) -> AutonomicGovernor {
    let (coord, handle) = make_coordinator_and_handle("gc-sweep-test");

    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        std::path::PathBuf::from("/dev/null"),
        std::path::PathBuf::from("/dev/null"),
    );
    gov.set_gc_sweep_cadence_ms(gc_cadence_ms);
    gov
}

// ---------------------------------------------------------------------------
// 1. First tick always fires the GC sweep
// ---------------------------------------------------------------------------

/// First tick must fire gc_sweep regardless of cadence — last_gc_sweep_secs is
/// None at startup, so the check `elapsed >= cadence` is vacuously true.
#[test]
fn first_tick_always_fires_gc_sweep() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor_with_gc_cadence(99_999_999);
    let t0 = SystemTime::now();
    let report = gov.tick(t0);
    assert!(
        report.gc_sweep_fired,
        "first tick must always fire the GC sweep regardless of cadence"
    );
}

// ---------------------------------------------------------------------------
// 2. Second tick does NOT fire when interval has not elapsed
// ---------------------------------------------------------------------------

/// With a large cadence, the second tick (0.1 ms after the first) must not
/// fire the GC sweep.
#[test]
fn second_tick_does_not_fire_before_interval_elapses() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor_with_gc_cadence(99_000);
    let t0 = SystemTime::now();
    let t1 = t0 + Duration::from_micros(100);   // 0.1 ms after t0

    let _ = gov.tick(t0);        // first tick fires the sweep
    let report2 = gov.tick(t1);
    assert!(
        !report2.gc_sweep_fired,
        "sweep must not fire on second tick when cadence has not elapsed"
    );
}

// ---------------------------------------------------------------------------
// 3. Cadence = 0 fires every tick
// ---------------------------------------------------------------------------

/// When gc_sweep_cadence_ms = 0, every tick fires the sweep — the zero cadence
/// is the test knob for exercising the sweep path without waiting 30 s.
#[test]
fn zero_cadence_fires_every_tick() {
    let _guard = crate::serial::shared();
    let mut gov = make_governor_with_gc_cadence(0);
    let t0 = SystemTime::now();
    let t1 = t0 + Duration::from_micros(100);

    let report1 = gov.tick(t0);
    let report2 = gov.tick(t1);
    assert!(report1.gc_sweep_fired, "first tick must fire when cadence = 0");
    assert!(report2.gc_sweep_fired, "second tick must fire when cadence = 0");
}

// ---------------------------------------------------------------------------
// 4. K-327: the GC sweep returns a stale signals row to new through the governor
// ---------------------------------------------------------------------------

/// Epoch seconds the SQLite estate manifest is stamped with on first open.
const NOW_SEC: i64 = 1_700_000_000;

/// Epoch seconds for the planted claim. Reclaim does not read the age of a claim,
/// so any valid lease-clock instant serves.
const PLANT_NOW_EPOCH_SECS: f64 = 1_700_000_000.0;

/// The signals stream id, as the lane's own queue names it.
fn signals() -> StreamId {
    StreamId("signals".to_string())
}

/// A signals-stream job with a fixed id.
fn signal_job(id: &str) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: signals(),
        submitted_at: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: format!("payload-{id}").into_bytes(),
        extensions: serde_json::Map::new(),
    }
}

/// A throwaway directory under the system temp dir, removed on drop.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A fresh, empty directory whose name carries `label` and a random suffix.
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("neuron-kit-{label}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("create scratch dir");
        ScratchDir(path)
    }

    /// The path of `name` inside this directory, as a string for the estate opener.
    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Opens an SQLite estate at `path`. Returns the coordinator and handle as the
/// governor takes them, and the estate's backing storage.
fn make_sqlite_estate(
    path: &str,
) -> (
    Arc<Mutex<EstateCoordinator>>,
    EstateHandle,
    Arc<dyn Storage>,
) {
    let sqlite = SqliteDrawerStore::from_path(path, NOW_SEC, None, 5.0)
        .expect("SQLite estate must open");
    let storage = sqlite
        .storage()
        .expect("a SQLite estate exposes its backing storage");
    let store: Arc<dyn LocusDrawerStore> = Arc::new(sqlite);
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("gc-sweep-k327"), 0, 100)
        .expect("estate open");
    (Arc::new(Mutex::new(coord)), handle, storage)
}

/// A QueueKit facade over the estate's queue sibling, opened as the production
/// lane opens it. The test plants and inspects rows through this facade.
fn open_queue_sibling(storage: &dyn Storage) -> QueueKit<Box<dyn QueueBackend>> {
    let cfg = storage
        .configuration()
        .queue_sibling("queue.sqlite")
        .expect("a SQLite estate has a queue sibling");
    let qs: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("queue sibling must open"));
    PersistenceKitBackend::open_schema(qs.as_ref()).expect("queue schema");
    QueueKit::new(Box::new(PersistenceKitBackend::new(qs)) as Box<dyn QueueBackend>)
}

/// A signal with an Event trigger whose emit writes nothing. The test needs the
/// lane minted, not any emission.
fn quiet_event_signal(name: &str) -> SchedulerSignalSpec {
    SchedulerSignalSpec {
        name: name.to_string(),
        trigger: SchedulerSignalTrigger::Event { name: name.to_string() },
        resource_cost: SchedulerResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: SchedulerConcurrencyPolicy::Single,
        emit: Arc::new(|_ctx: &SchedulerSignalContext| -> Vec<SchedulerSignalEmission> {
            Vec::new()
        }),
    }
}

/// K-327: a signals row claimed and never replied, with no live drain lease, is
/// returned to new by the governor's GC sweep on the tick. The sweep runs only
/// when a scheduler exists, so the test registers a signal first to mint the lane.
#[test]
fn k327_gc_sweep_returns_stale_signals_row_to_new_through_governor() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("gc-k327");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        PathBuf::from("/dev/null"),
        PathBuf::from("/dev/null"),
    );
    let now = SystemTime::now();
    let _ = gov.register_standing_signal(quiet_event_signal("k327-probe"), now);

    {
        let queue = open_queue_sibling(storage.as_ref());
        queue
            .send(&signal_job("k327-stale-0001"))
            .expect("enqueue on the signals stream");
        let claimed = queue
            .drain_for_stream(&signals(), 10, PLANT_NOW_EPOCH_SECS)
            .expect("claim the planted row");
        assert_eq!(claimed.len(), 1, "setup: the planted row must be claimed");
        assert_eq!(
            queue.in_flight_count_for_stream(&signals()).expect("in-flight count"),
            1,
            "setup: a claimed, unreplied row is in flight before the tick"
        );
    }

    let report = gov.tick(now);
    assert!(report.gc_sweep_fired, "setup: the first tick fires the GC sweep");

    let queue = open_queue_sibling(storage.as_ref());
    assert_eq!(
        queue.in_flight_count_for_stream(&signals()).expect("in-flight count"),
        0,
        "K-327: the governor's GC sweep must return a stale signals row to new"
    );
    assert_eq!(
        queue.pending_count_for_stream(&signals()).expect("pending count"),
        1,
        "the reclaimed row must be back in new"
    );
}

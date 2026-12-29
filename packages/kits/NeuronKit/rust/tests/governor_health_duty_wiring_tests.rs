// codechi:test rit
//! Governor wiring for the production performance-health duty.
//!
//! Both governors install `EstatePerformanceHealthDuty`; scoped maintenance
//! runs the duty when its 24 h cadence is due, matching the Swift governor's
//! production wiring. The Rust governor uses `MaintenanceDaemon::with_duty`.
//! This file drives the same closure the `maintenance-daemon` signal uses and
//! checks that the installed duty emits `neuronkit.perf_health.*` telemetry
//! from the estate's seeded audit events.
//!
//! The assertion pins production wiring, not just the duty in isolation.
//! Metric values, paging and watermark vectors for the Rust adapter live in
//! `estate_performance_health_duty_tests.rs`, matching Swift
//! `EstatePerformanceHealthDuty`.
//!
//! The clock is set with the public `with_clock` seam. The maintenance closure
//! takes the coordinator lock and calls `run_cycle_scoped`, which reports the
//! duty as due. The closure releases coordinator and maintenance guards before
//! the duty reads audit events through GLK.
//!
//! Governor metric captures hold `serial::capture()` or the restoring
//! `serial::exclusive()` guard while configuring the coordinator-aware sink.

use crate::serial;

use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{Intellectus, StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::AutonomicGovernor;

/// Records every sample it receives.
#[derive(Default)]
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
    coordinator: Option<Arc<Mutex<EstateCoordinator>>>,
    coordinator_available: std::sync::atomic::AtomicBool,
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        if let StatSample::Metric { name, .. } = &sample {
            if name == "neuronkit.perf_health.ingest_sample_count" {
                if let Some(coord) = &self.coordinator {
                    self.coordinator_available.store(coord.try_lock().is_ok(), std::sync::atomic::Ordering::SeqCst);
                }
            }
        }
        self.samples.lock().unwrap().push(sample);
    }
}

/// Names of every captured `neuronkit.perf_health.*` metric, in emission order.
fn perf_health_metric_names(sink: &CapturingSink) -> Vec<String> {
    sink.samples
        .lock()
        .unwrap()
        .iter()
        .filter_map(|s| match s {
            StatSample::Metric { name, .. } if name.starts_with("neuronkit.perf_health.") => {
                Some(name.clone())
            }
            _ => None,
        })
        .collect()
}

struct Estate {
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    store: Arc<dyn LocusDrawerStore>,
}

/// A fresh in-memory estate with an empty audit log.
fn open_estate() -> Estate {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("InMemoryDrawerStore::new"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("perf-health-wiring-test"), 0, 100)
        .expect("coord.open");
    Estate {
        coord: Arc::new(Mutex::new(coord)),
        handle,
        store,
    }
}

/// Captures one drawer at `now` (epoch ms) and returns its id.
fn capture_at(estate: &Estate, content: &str, now: i64) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "perf-health-wiring-test",
        "no-embedding",
    );
    let c = estate.coord.lock().unwrap();
    c.capture(&estate.handle, frame, now).expect("capture").id
}

/// Two single-row ingests with an encode each, so the audit log holds timing
/// material the duty can derive a sample from.
fn seed_two_ingests(estate: &Estate) {
    let a = capture_at(estate, "content A", 1_000_000);
    let b = capture_at(estate, "content B", 1_000_100);
    estate
        .store
        .append_encode_complete_marker(&a, 1, "unit-1", 1_000_040)
        .expect("encodeComplete A");
    estate
        .store
        .append_encode_complete_marker(&b, 1, "unit-1", 1_000_150)
        .expect("encodeComplete B");
}

/// A governor over `estate` with the clock set to `secs` epoch seconds. The
/// topology and pool-reduce cadences are `u64::MAX`, so they never fire and the
/// scoped maintenance cycle is the only work under test.
fn governor_at(estate: &Estate, secs: u64) -> AutonomicGovernor {
    let pool_dir = std::path::PathBuf::from("/tmp/perf-health-wiring-test-pool-NONEXISTENT");
    let pool_table = std::path::PathBuf::from("/tmp/perf-health-wiring-test-table-NONEXISTENT.bin");
    AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&estate.coord),
        estate.handle.clone(),
        u64::MAX,
        None,
        u64::MAX,
        pool_dir,
        pool_table,
    )
    .with_clock(Arc::new(move || UNIX_EPOCH + Duration::from_secs(secs)))
}

/// The `maintenance-daemon` signal's cycle, run once with the health cadence
/// due (no prior run). The seeded estate has two ingests, so the duty must emit
/// `neuronkit.perf_health.ingest_sample_count`.
#[test]
fn maintenance_cycle_emits_perf_health_metrics_on_first_run() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let estate = open_estate();
    seed_two_ingests(&estate);

    let gov = governor_at(&estate, 1_700_000_000);
    let cycle = gov.maintenance_tombstone_cycle();
    let result = cycle();
    let names = perf_health_metric_names(&sink);
    drop(_guard);

    assert!(result.is_ok(), "setup: the maintenance cycle must run, got {result:?}");
    assert!(
        names.iter().any(|n| n == "neuronkit.perf_health.ingest_sample_count"),
        "the scoped maintenance cycle must run the production health duty and emit \
         neuronkit.perf_health.ingest_sample_count; the Rust governor never calls \
         with_duty, so no perf_health metric was emitted. Metrics seen: {names:?}"
    );
}

#[test]
fn health_duty_runs_after_coordinator_guard_is_released() {
    let _guard = serial::exclusive();
    let estate = open_estate();
    seed_two_ingests(&estate);
    let sink = Arc::new(CapturingSink {
        coordinator: Some(Arc::clone(&estate.coord)),
        ..Default::default()
    });
    Intellectus::install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    Intellectus::set_enabled(true);
    let mut gov = governor_at(&estate, 1_700_000_000);
    let cycle = gov.maintenance_tombstone_cycle();
    let spec = genius_locus_kit::brain::signals::maintenance::MaintenanceSignal::spec(
        Arc::new(move || cycle()),
    );
    gov.register_standing_signal(spec, UNIX_EPOCH + Duration::from_secs(1_699_996_400));
    let report = gov.tick(UNIX_EPOCH + Duration::from_secs(1_700_000_000));
    let names = perf_health_metric_names(&sink);
    drop(_guard);
    assert!(report.signals_ticked, "tick must drive the registered maintenance signal");
    assert_eq!(names.iter().filter(|name| *name == "neuronkit.perf_health.ingest_sample_count").count(), 1,
        "the tick must execute one due GLK health read");
    assert!(sink.coordinator_available.load(std::sync::atomic::Ordering::SeqCst),
        "health duty must run after the coordinator guard is released");
}

/// A real corpus read failure must reach the governor's inline THETA Err arm.
#[test]
fn inline_theta_retrain_error_reports_once_without_degraded() {
    use corpus_kit::corpus::EmbeddingModelConfig;
    use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
    use genius_locus_kit::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::test_support::{FaultCell, FaultingStorage};
    use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, StorageError};

    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let cell = FaultCell::for_table("vector_generations");
    let faulting: Arc<dyn Storage> = Arc::new(FaultingStorage::new(storage, cell.clone()));
    let store_storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let EstateDatabaseState::New(new_database) = classify(store_storage.as_ref()).expect("classify fresh storage") else {
        panic!("a fresh in-memory storage classifies as new");
    };
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(store_storage, 0, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.provision(
        new_database, Arc::clone(&store), faulting, None,
        OwnerCredentials::new("theta-error-test"),
        EstateProvisionParams {
            estate_name: "THETA error test".into(), kind: EstateKind::Glk,
            zoom_window_low: 0, zoom_window_high: 100,
            framework_profile: "KnowledgeWork".into(), sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Ephemeral,
        }, vec![EmbeddingModelConfig::Deterministic],
    ).expect("provision a corpus-backed estate");
    assert!(coordinator.corpus_for(&handle).is_some(), "THETA requires a real corpus");
    let estate = Estate { coord: Arc::new(Mutex::new(coordinator)), handle, store };
    let mut governor = governor_at(&estate, 1_700_000_000);
    cell.arm(StorageError::BackendUnavailable { reason: "INJECTED_THETA_RETRAIN_FAILURE".into() });
    governor.tick(UNIX_EPOCH + Duration::from_secs(1_700_000_000));
    let samples = sink.samples.lock().unwrap();
    let errors: Vec<_> = samples.iter().filter(|sample| matches!(sample,
        StatSample::Metric { name, .. } if name == "neuronkit.dream.theta_retrain_error"
    )).collect();
    let degraded = samples.iter().filter(|sample| matches!(sample,
        StatSample::Metric { name, .. } if name == "neuronkit.dream.theta_retrain_degraded"
    )).count();
    drop(_guard);
    assert_eq!(errors.len(), 1, "the real inline THETA failure must emit exactly once: {samples:?}");
    assert_eq!(degraded, 0, "an Err is not a degraded result");
    if let StatSample::Metric { tags, .. } = errors[0] {
        assert!(tags.get("error").is_some_and(|error| !error.is_empty()));
    }
}

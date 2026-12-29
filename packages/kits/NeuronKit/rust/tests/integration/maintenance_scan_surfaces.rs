//! RIT: real GeniusLocusKit lifecycle gates joined to NeuronKit's production
//! maintenance reader, cycle, sink and governor (S-588 amended by S-593).
//! Twin: MaintenanceScanSurfacesTests.swift. No wall-clock waits or live models.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::coordinator::{EstateCoordinator, VerbDispatchError};
use genius_locus_kit::handle::EstateHandle;
use intellectus_lib::{StatSample, StatsSink};
use locus_kit::adjectives::State;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::learned_reference::LearnedReference;
use locus_kit::proposal_operational::{ProposalConfidenceBucket, ProposalGeneratedByClass, ProposalKind, ProposalTargetObjectType};
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::maintenance_cycle::{
    MaintenanceCategories, MaintenanceDaemon, MaintenanceScan, MaintenanceSubstrateReader, PerformanceHealthDuty,
};
use neuron_kit::{EstateMaintenanceReader, EstateMaintenanceSink};

const NOW_MILLIS: i64 = 1_700_000_000_000;

struct Estate {
    coordinator: EstateCoordinator,
    handle: EstateHandle,
    store: Arc<dyn DrawerStore>,
}

fn estate() -> Estate {
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("in-memory store"));
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(Arc::clone(&store), OwnerCredentials::new("maintenance-scan-rit"), 0, 100)
        .expect("open estate");
    coordinator.capture(&handle, CaptureFrame::new(
        "A maintenance scan must not become an empty success after close.",
        CaptureChannel::Typed, "maintenance-scan-rit", LatticeAnchor::udc("000"),
        "integration", "no-embedding",
    ), NOW_MILLIS).expect("capture control drawer");
    let reader = EstateMaintenanceReader::new(&coordinator, &handle, NOW_MILLIS);
    assert_eq!(reader.scan().expect("live scan").aged_active.len(), 1);
    Estate { coordinator, handle, store }
}

fn assert_no_maintenance_writes(store: &dyn DrawerStore) {
    assert!(store.all_proposals().expect("proposal rows").is_empty());
    assert!(store.all_diary_entries().expect("diary rows").iter()
        .all(|entry| entry.agent_name != "maintenance-daemon"));
}

struct ObservedHealthDuty(Arc<AtomicUsize>);

impl PerformanceHealthDuty for ObservedHealthDuty {
    fn run_health_duty(
        &mut self, watermark_ms: i64, _now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(watermark_ms)
    }
}

fn assert_failed_cycle(estate: &Estate, expected: VerbDispatchError) {
    let reader = EstateMaintenanceReader::new(
        &estate.coordinator, &estate.handle, NOW_MILLIS,
    );
    assert_eq!(reader.scan().expect_err("scan must surface lifecycle failure"), expected);
    let calls = Arc::new(AtomicUsize::new(0));
    let mut daemon = MaintenanceDaemon::new(Default::default())
        .with_duty(Box::new(ObservedHealthDuty(Arc::clone(&calls))));
    let before = serde_json::to_value(daemon.daemon_state()).expect("state before");
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS);
    assert_no_maintenance_writes(estate.store.as_ref());

    assert_eq!(daemon.run_cycle_scoped(
        1_700_000_000.0, &reader, &mut sink, MaintenanceCategories::ALL,
    ).expect_err("scoped cycle must not swallow the scan error"), expected);
    assert_eq!(daemon.run_cycle(1_700_000_000.0, &reader, &mut sink)
        .expect_err("full cycle must stop before its health duty"), expected);
    assert_eq!(daemon.pump(1_700_000_000.0, &reader, &mut sink)
        .expect_err("pump must not stamp a failed cycle"), expected);

    assert_eq!(serde_json::to_value(daemon.daemon_state()).expect("state after"), before);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(sink.write_errors.is_empty());
    assert_no_maintenance_writes(estate.store.as_ref());
}

#[test]
fn zit_forbidden_scan_reads_admitted_rows_and_capture_refuses_secret_public() {
    use genius_locus_kit::verbs::lexicon::VerbError;
    use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};

    let estate = estate();
    for (content, sensitivity, exportability) in [
        ("secret private", AdjectiveSensitivity::Secret, AdjectiveExportability::Private),
        ("normal public", AdjectiveSensitivity::Normal, AdjectiveExportability::Public),
    ] {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "maintenance",
            LatticeAnchor::udc("000"), "integration", "no-embedding");
        frame.sensitivity = sensitivity;
        frame.exportability = exportability;
        estate.coordinator.capture(&estate.handle, frame, NOW_MILLIS).expect("admitted capture");
    }
    let mut forbidden = CaptureFrame::new("secret public", CaptureChannel::Typed, "maintenance",
        LatticeAnchor::udc("000"), "integration", "no-embedding");
    forbidden.sensitivity = AdjectiveSensitivity::Secret;
    forbidden.exportability = AdjectiveExportability::Public;
    match estate.coordinator.capture(&estate.handle, forbidden, NOW_MILLIS) {
        Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason })) => {
            assert_eq!(verb, "capture");
            assert!(reason.contains("I-22: secret row cannot be exportable"), "{reason}");
        }
        other => panic!("expected I-22 capture refusal, got {other:?}"),
    }
    let scan = EstateMaintenanceReader::new(&estate.coordinator, &estate.handle, NOW_MILLIS)
        .scan().expect("scan");
    assert!(scan.forbidden_drawer_ids.is_empty());
}

#[test]
fn rit_closed_estate_scan_error_reaches_cycle_without_writes_or_health_duty() {
    let mut estate = estate();
    estate.coordinator.close(&estate.handle).expect("close estate");
    let expected = VerbDispatchError::EstateNotOpen { estate_uuid: estate.handle.estate_uuid };
    assert_failed_cycle(&estate, expected);
}

#[test]
fn rit_quiesced_estate_scan_error_reaches_cycle_without_writes_or_health_duty() {
    let mut estate = estate();
    estate.coordinator.quiesce(&estate.handle).expect("quiesce estate");
    let expected = VerbDispatchError::EstateQuiesced { estate_uuid: estate.handle.estate_uuid };
    assert_failed_cycle(&estate, expected);
    estate.coordinator.close(&estate.handle).expect("close quiesced estate");
}

#[test]
fn rit_open_estate_cycle_writes_diary_and_runs_due_health_duty() {
    let mut estate = estate();
    let calls = Arc::new(AtomicUsize::new(0));
    let mut daemon = MaintenanceDaemon::new(Default::default())
        .with_duty(Box::new(ObservedHealthDuty(Arc::clone(&calls))));
    let reader = EstateMaintenanceReader::new(&estate.coordinator, &estate.handle, NOW_MILLIS);
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS);
    assert_no_maintenance_writes(estate.store.as_ref());
    daemon.run_cycle(1_700_000_000.0, &reader, &mut sink).expect("live cycle");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(daemon.daemon_state().cycle_count, 1);
    assert!(sink.write_errors.is_empty());
    let entries = estate.store.all_diary_entries().expect("stored diary");
    let maintenance: Vec<_> = entries.iter()
        .filter(|entry| entry.agent_name == "maintenance-daemon").collect();
    assert_eq!(maintenance.len(), 1);
    assert_eq!(maintenance[0].topic, "maintenance-cycle");
    estate.coordinator.close(&estate.handle).expect("close live estate");
}

#[test]
fn zit_reference_drift_files_system_state_through_glk() {
    let estate = estate();
    let mut reference = LearnedReference::new(
        "drifted-reference".into(), "".into(), "https://example.invalid/reference".into(),
        LatticeAnchor::udc("000"), "integration".into(), 1_600_000_000_000,
    );
    reference.operational_bitmap = 1024;
    estate.store.add_learned_reference(&reference).expect("add reference");
    let reader = EstateMaintenanceReader::new(&estate.coordinator, &estate.handle, NOW_MILLIS);
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS);
    let mut daemon = MaintenanceDaemon::new(Default::default());
    daemon.run_cycle(1_700_000_000.0, &reader, &mut sink).expect("cycle completes");
    assert!(sink.write_errors.is_empty(), "{:?}", sink.write_errors);
    assert_eq!(estate.store.read_diary("maintenance-daemon", 10).expect("diary").len(), 1);
    let proposals = estate.store.proposals_for_target(&reference.id).expect("proposals");
    assert_eq!(proposals.len(), 1);
    let proposal = &proposals[0];
    assert_eq!(proposal.proposal_kind(), ProposalKind::NewTunnel);
    assert_eq!(proposal.state(), State::Pending);
    assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::SystemState);
    assert_eq!(proposal.generated_by_class(), ProposalGeneratedByClass::DreamingDaemon);
    assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::High);
    assert_eq!(proposal.lattice_anchor.udc_code, "005");
    assert_eq!(proposal.id, "maintenance-1700000000000-drifted-reference");
}

/// Serves a scan the real `EstateMaintenanceReader` took while the estate was
/// live: the real reader cannot read a quiesced estate.
struct SnapshotReader(MaintenanceScan);

impl MaintenanceSubstrateReader for SnapshotReader {
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
        Ok(self.0.clone())
    }
}

#[test]
fn zit_refused_candidate_on_quiesced_estate_is_refiled_when_live() {
    let mut estate = estate();
    let drawer = estate.coordinator.capture(&estate.handle, CaptureFrame::new(
        "An old drawer awaiting maintenance", CaptureChannel::Typed, "maintenance",
        LatticeAnchor::udc("000"), "integration", "no-embedding",
    ), 1_600_000_000_000).expect("capture old drawer");
    let key = format!("decay|{}", drawer.id);
    let snapshot = SnapshotReader(EstateMaintenanceReader::new(
        &estate.coordinator, &estate.handle, NOW_MILLIS,
    ).scan().expect("live scan"));
    let mut daemon = MaintenanceDaemon::new(Default::default());
    estate.coordinator.quiesce(&estate.handle).expect("quiesce");
    {
        let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS);
        daemon.run_cycle(1_700_000_000.0, &snapshot, &mut sink).expect("quiesced cycle");
    }
    assert!(!daemon.daemon_state().proposed_keys.contains(&key), "refused candidate was recorded");
    assert!(estate.store.proposals_for_target(&drawer.id).expect("proposals").is_empty());
    estate.coordinator.close(&estate.handle).expect("close quiesced estate");
    estate.handle = estate.coordinator.open(
        Arc::clone(&estate.store), OwnerCredentials::new("maintenance-scan-rit"), 0, 100,
    ).expect("reopen estate");
    let reader = EstateMaintenanceReader::new(&estate.coordinator, &estate.handle, NOW_MILLIS);
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS + 300_000);
    daemon.run_cycle(1_700_000_000.0 + 300.0, &reader, &mut sink).expect("live cycle");
    assert!(sink.write_errors.is_empty(), "{:?}", sink.write_errors);
    assert_eq!(estate.store.proposals_for_target(&drawer.id).expect("proposals").len(), 1);
    assert!(daemon.daemon_state().proposed_keys.contains(&key));
}

#[derive(Default)]
struct HealthMetrics(Mutex<Vec<String>>);

impl StatsSink for HealthMetrics {
    fn receive(&self, sample: StatSample) {
        if let StatSample::Metric { name, .. } = sample {
            if name.starts_with("neuronkit.perf_health.") {
                self.0.lock().expect("health metrics").push(name);
            }
        }
    }
}

impl HealthMetrics {
    fn take_names(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().expect("health metrics"))
    }
}

#[test]
fn rit_governor_maintenance_cycle_surfaces_closed_estate_scan_failure() {
    let metrics = Arc::new(HealthMetrics::default());
    let _capture = super::serial::capture(Arc::clone(&metrics));

    // Exercise the actual governor-installed duty while open, then keep a fresh
    // governor's duty due for the closed-estate failure below.
    let control = estate();
    let control_coordinator = Arc::new(Mutex::new(control.coordinator));
    let control_governor = AutonomicGovernor::new(
        Arc::clone(&control_coordinator), control.handle,
    ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)));
    control_governor.maintenance_tombstone_cycle()().expect("live governor cycle");
    assert_eq!(metrics.take_names().iter()
        .filter(|name| *name == "neuronkit.perf_health.ingest_sample_count").count(), 1);
    control_coordinator.lock().expect("control coordinator")
        .close(&control.handle).expect("close control estate");
    metrics.take_names();

    let estate = estate();
    let handle = estate.handle;
    let store = Arc::clone(&estate.store);
    let coordinator = Arc::new(Mutex::new(estate.coordinator));
    let governor = AutonomicGovernor::new(Arc::clone(&coordinator), handle)
        .with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)));
    let cycle = governor.maintenance_tombstone_cycle();
    coordinator.lock().expect("coordinator").close(&handle).expect("close estate");
    assert_no_maintenance_writes(store.as_ref());
    let error = cycle().expect_err("governor must surface failed scan, not Ok(0)");
    assert!(error.starts_with("maintenance scan failed: EstateNotOpen"), "{error}");
    assert_no_maintenance_writes(store.as_ref());
    // A closed-handle health read would emit duty_error; neither that nor a
    // successful-health metric may be observed after the failed scan.
    assert!(metrics.take_names().is_empty());
}

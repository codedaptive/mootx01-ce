use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::learned_reference::LearnedReference;
use locus_kit::proposal_operational::{ProposalConfidenceBucket, ProposalTargetObjectType};
use neuron_kit::autonomic_governor::AutonomicGovernor;

use super::dream_state_estate::DreamStateEstate;

#[test]
fn governor_decay_proposal_and_diary_use_glk() {
    // The governor's maintenance cycle emits perf-health metrics; stay out of other tests' captures.
    let _shared = super::serial::shared();
    let estate = DreamStateEstate::open();
    let drawer = estate.coordinator.capture(&estate.handle, CaptureFrame::new(
        "An old drawer awaiting maintenance", CaptureChannel::Typed, "maintenance",
        LatticeAnchor::udc("000"), "integration", "no-embedding",
    ), 1_600_000_000_000).unwrap();
    let coord = Arc::new(Mutex::new(estate.coordinator));
    let pool = std::env::temp_dir().join(format!("governor-glk-{}", uuid::Uuid::new_v4()));
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord), estate.handle, u64::MAX, None,
        u64::MAX, pool.join("pool"), pool.join("table"),
    ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)));

    assert_eq!(governor.maintenance_decay_cycle()().unwrap(), 1);
    let diary = estate.store.all_diary_entries().unwrap();
    let entry = diary.iter().find(|entry| entry.agent_name == "maintenance-daemon"
        && entry.id.starts_with("maintenance-")).unwrap();
    assert_eq!(entry.entry, "maintenance cycle 1: audit-checked true, decay 1, tombstone 0, byReference-drift 0, proposed 1, suppressed 0, qid-retried 0, qid-resolved 0, qid-proposed 0, qid-pending 0, node-invariant-violations 0");
    assert_eq!(entry.room, "diary");
    let proposals = estate.store.all_proposals().unwrap();
    let proposal = proposals.iter().find(|p| p.target_row_id == drawer.id).unwrap();
    assert!(!proposal.id.starts_with("maintenance-"), "{}", proposal.id);
    assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::Drawer);
    assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::Null);
}

#[test]
fn governor_qid_retry_flips_enrichment_status_through_glk() {
    let _shared = super::serial::shared();
    let estate = DreamStateEstate::open();
    let drawer = estate.coordinator.capture(&estate.handle, CaptureFrame::new(
        "zxcvqwertyasdfgh qwertyzxcvb", CaptureChannel::Typed, "maintenance",
        LatticeAnchor::udc("000"), "integration", "no-embedding",
    ), 1_700_000_000_000).unwrap();
    let pending = (drawer.provenance & !(0x3F_i64 << 36)) | (1_i64 << 36);
    estate.store.mutate_provenance(&drawer.id, pending, "test", None, 1_700_000_000_000).unwrap();
    assert_eq!(estate.store.get_drawer(&drawer.id).unwrap().unwrap().provenance, pending);

    let coord = Arc::new(Mutex::new(estate.coordinator));
    let pool = std::env::temp_dir().join(format!("governor-glk-{}", uuid::Uuid::new_v4()));
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, estate.handle, u64::MAX, None,
        u64::MAX, pool.join("pool"), pool.join("table"),
    ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)));
    governor.maintenance_decay_cycle()().unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap().provenance;
    assert_eq!(after, (pending & !(0x3F_i64 << 36)) | (4_i64 << 36));
    let events = estate.store.audit_events_for_row(&drawer.id).unwrap();
    let enrichment: Vec<_> = events.iter()
        .filter(|event| event.reason.as_deref() == Some("maintenance: enrichment-status retry"))
        .collect();
    assert_eq!(enrichment.len(), 1);
    assert_eq!(enrichment[0].actor, "maintenance-daemon");
    let _ = std::fs::remove_dir_all(pool);
}

#[test]
fn governor_by_reference_drift_keeps_system_state_proposal() {
    // The governor's maintenance cycle emits perf-health metrics; stay out of other tests' captures.
    let _shared = super::serial::shared();
    let estate = DreamStateEstate::open();
    let mut reference = LearnedReference::new(
        "drifted-reference".into(), "".into(), "https://example.invalid/reference".into(),
        LatticeAnchor::udc("000"), "integration".into(), 1_600_000_000_000,
    );
    reference.operational_bitmap = 1024; // minor drift: raw 16 in bits 6–11
    estate.store.add_learned_reference(&reference).unwrap();
    let coord = Arc::new(Mutex::new(estate.coordinator));
    let pool = std::env::temp_dir().join(format!("governor-glk-{}", uuid::Uuid::new_v4()));
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, estate.handle, u64::MAX, None,
        u64::MAX, pool.join("pool"), pool.join("table"),
    ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)));
    assert_eq!(governor.maintenance_by_reference_cycle()().unwrap(), 1);
    let proposals = estate.store.all_proposals().unwrap();
    let proposal = proposals.iter().find(|p| p.target_row_id == reference.id).unwrap();
    assert!(proposal.id.starts_with("maintenance-1700000000000-"));
    assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::SystemState);
    assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::High);
    assert_eq!(proposal.lattice_anchor.udc_code, "005");
}

#[test]
fn quiesced_governor_does_not_register_producer_caches() {
    let _shared = super::serial::shared();
    let mut estate = DreamStateEstate::open();
    estate.seed_used_pair();
    estate.coordinator.quiesce(&estate.handle).unwrap();
    let coord = Arc::new(Mutex::new(estate.coordinator));
    let pool = std::env::temp_dir().join(format!("governor-glk-{}", uuid::Uuid::new_v4()));
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord), estate.handle, u64::MAX, None,
        u64::MAX, pool.join("pool"), pool.join("table"),
    );
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(1_700_000_000));
    assert!(report.preference_fired);
    assert!(!report.graph_centrality_fired);
    {
        let mut guard = coord.lock().unwrap();
        assert!(guard.graph_cache(&estate.handle).is_none());
        assert!(guard.preference_store(&estate.handle).is_none());
        guard.close(&estate.handle).unwrap();
        let reopened = guard.open(Arc::clone(&estate.store), OwnerCredentials::new("dream-state-rit"), 0, 100).unwrap();
        assert_eq!(reopened, estate.handle);
    }
    governor.tick(UNIX_EPOCH + Duration::from_secs(1_700_086_400));
    let guard = coord.lock().unwrap();
    assert!(guard.graph_cache(&estate.handle).is_some());
    assert!(guard.preference_store(&estate.handle).is_some());
    drop(guard);
    let _ = std::fs::remove_dir_all(pool);
}

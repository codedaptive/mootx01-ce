//! `EstateMaintenanceSink` over a real in-memory estate opened through the GLK
//! coordinator: drawer-target and audit-integrity proposals, the cycle diary,
//! and the enrichment flip go through GLK.

use locus_kit::adjectives::State;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::proposal_operational::{
    ProposalConfidenceBucket, ProposalGeneratedByClass, ProposalKind, ProposalTargetObjectType,
};
use neuron_kit::estate_maintenance_sink::EstateMaintenanceSink;
use neuron_kit::maintenance_cycle::{MaintenanceDiaryEntry, MaintenanceProposalSink, ProposeFrameOut};

use super::dream_state_estate::{DreamStateEstate, NOW_MILLIS};

/// The sink instant, in epoch milliseconds, sub-second part included:
/// 2026-03-14T15:09:26.535Z (R-221). The sink stores it as given.
const SINK_NOW_MS: i64 = 1_773_500_966_535;

/// Drawer-target proposals go through GLK propose: GLK's own id and the
/// drawer-target provenance, at the sink's instant. The stored kind is GLK's
/// substrate mapping (coordinator `map_brain_kind_to_substrate`): MutateCandidate
/// and Enrichment both store as MutateDrawer, so the row cannot tell them apart.
#[test]
fn propose_writes_drawer_target_proposal_through_glk() {
    for (kind, stored_kind) in [
        ("mutateCandidate", ProposalKind::MutateDrawer),
        ("mutateDrawer", ProposalKind::MutateDrawer),
        ("enrichment", ProposalKind::MutateDrawer),
    ] {
        let estate = DreamStateEstate::open();
        let target = estate.capture_drawer();
        let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, SINK_NOW_MS);
        sink.propose(ProposeFrameOut {
            target: target.clone(),
            kind: kind.into(),
            justification: format!("maintenance: decay candidate; drawer {target}"),
        }).expect("propose");
        assert!(sink.write_errors.is_empty(), "{kind}: write errors: {:?}", sink.write_errors);
        let proposals = estate.store.proposals_for_target(&target).expect("proposals");
        assert_eq!(proposals.len(), 1, "{kind}: expected one proposal");
        let proposal = &proposals[0];
        assert!(!proposal.id.starts_with("maintenance-"), "{kind}: {}", proposal.id);
        assert_eq!(proposal.filed_at, SINK_NOW_MS, "{kind}");
        assert!(proposal.justification.as_deref().unwrap_or("").contains("decay candidate"), "{kind}");
        assert_eq!(proposal.proposal_kind(), stored_kind, "{kind}");
        assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::Drawer, "{kind}");
        assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::Null, "{kind}");
    }
}

#[test]
fn propose_files_audit_integrity_through_glk_system_state() {
    let estate = DreamStateEstate::open();
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, SINK_NOW_MS);
    sink.propose(ProposeFrameOut {
        target: "audit-break-1699999999000".into(),
        kind: "other:audit_integrity".into(),
        justification: "maintenance: system-state remediation".into(),
    }).expect("propose");
    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
    let proposals = estate.store.proposals_for_target("audit-break-1699999999000").expect("proposals");
    assert_eq!(proposals.len(), 1, "expected one proposal");
    let proposal = &proposals[0];
    assert_eq!(proposal.proposal_kind(), ProposalKind::NewTunnel);
    assert_eq!(proposal.state(), State::Pending);
    assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::SystemState);
    assert_eq!(proposal.generated_by_class(), ProposalGeneratedByClass::DreamingDaemon);
    assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::High);
    assert_eq!(proposal.lattice_anchor.udc_code, "005");
    assert_eq!(proposal.id, "maintenance-1773500966535-audit-break-1699999999000");
    assert_eq!(proposal.filed_at, SINK_NOW_MS);
}

#[test]
fn record_cycle_diary_writes_entry_through_glk() {
    let estate = DreamStateEstate::open();
    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, SINK_NOW_MS);
    sink.record_cycle_diary(MaintenanceDiaryEntry {
        agent_name: "maintenance-daemon".into(),
        entry: "maintenance cycle 1: audit-checked false, decay 0, tombstone 0, \
                byReference-drift 0, proposed 0, suppressed 0"
            .into(),
        topic: "maintenance-cycle".into(),
        wing: "wing_maintenance-daemon".into(),
        room: "diary".into(),
    });
    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
    let entries = estate.store.read_diary("maintenance-daemon", 10).expect("read_diary");
    assert_eq!(entries.len(), 1, "expected one diary entry");
    assert_eq!(entries[0].id, "maintenance-1773500966535-0");
    assert_eq!(entries[0].agent_name, "maintenance-daemon");
    assert_eq!(entries[0].topic, "maintenance-cycle");
    assert_eq!(entries[0].entry, "maintenance cycle 1: audit-checked false, decay 0, tombstone 0, byReference-drift 0, proposed 0, suppressed 0");
    assert_eq!(entries[0].room, "diary");
    assert_eq!(entries[0].wing, "wing_maintenance-daemon");
    assert_eq!(entries[0].filed_at, SINK_NOW_MS);
    assert_eq!(entries[0].embedding_model_id, "no-embedding");
}

/// The enrichment flip lands through GLK: the drawer's provenance becomes the
/// new value, and its one audit event names the maintenance daemon and carries
/// the method's instant, not the sink's construction instant (the sink is built
/// at `NOW_MILLIS`).
#[test]
fn update_enrichment_status_flips_provenance_through_glk() {
    let estate = DreamStateEstate::open();
    let row_id = estate.capture_drawer();
    let prior = estate.store.get_drawer(&row_id).expect("read").expect("drawer").provenance;
    // Enrichment status lives in provenance bits 36-41; 2 is qid_completed.
    let completed = (prior & !(0x3F_i64 << 36)) | (2_i64 << 36);

    let mut sink = EstateMaintenanceSink::new(&estate.coordinator, estate.handle, NOW_MILLIS);
    sink.update_enrichment_status(&row_id, completed, 1_773_500_966.535);
    assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);

    let after = estate.store.get_drawer(&row_id).expect("read").expect("drawer").provenance;
    assert_eq!(after, completed, "the drawer's provenance must be the flipped value");
    let events = estate.store.audit_events_for_row(&row_id).expect("audit read");
    let enrichment: Vec<_> = events
        .iter()
        .filter(|e| e.reason.as_deref() == Some("maintenance: enrichment-status retry"))
        .collect();
    assert_eq!(enrichment.len(), 1, "one enrichment write must write exactly one audit event");
    assert_eq!(enrichment[0].actor, "maintenance-daemon");
    assert_eq!(enrichment[0].hlc.physical_time, 1_773_500_966_535);
}

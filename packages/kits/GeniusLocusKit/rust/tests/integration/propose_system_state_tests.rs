use std::sync::Arc;

use genius_locus_kit::brain::scheduler::api::ProposalKind as BrainKind;
use genius_locus_kit::coordinator::{EstateCoordinator, VerbDispatchError};
use genius_locus_kit::verbs::{SystemStateProposeFrame, VerbError};
use locus_kit::adjectives::State;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::proposal_operational::{
    ProposalConfidenceBucket, ProposalConfirmationSource, ProposalGeneratedByClass,
    ProposalKind, ProposalTargetObjectType,
};

#[test]
fn propose_system_state_cases() {
    const ID: &str = "maintenance-1773500966535-0";
    const NOW: i64 = 1_773_500_966_535;
    const TARGET: &str = "audit-break-<tag>";

    for case in ["filed", "quiesced", "draining", "stale", "empty_id", "empty_target", "duplicate"] {
        let mut coordinator = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let handle = coordinator
            .open_with_federation(store.clone(), OwnerCredentials::new("owner"), 0, 100, true)
            .expect("open estate");
        let mut frame = SystemStateProposeFrame {
            id: ID.into(),
            target: TARGET.into(),
            kind: BrainKind::DisciplineViolation,
            justification: Some("audit integrity".into()),
        };
        let drawers_before = store.all_drawers().unwrap();
        if case == "duplicate" {
            coordinator.propose_system_state(&handle, frame.clone(), NOW).unwrap();
            frame.target = "audit-break-other".into();
            frame.justification = Some("replacement".into());
        }
        let proposals_before = coordinator.estate_for(&handle).unwrap().all_proposals().unwrap();
        match case {
            "quiesced" => coordinator.quiesce(&handle).unwrap(),
            "draining" => coordinator.drain(&handle).unwrap(),
            "stale" => coordinator.close(&handle).unwrap(),
            "empty_id" => frame.id.clear(),
            "empty_target" => frame.target.clear(),
            _ => {}
        }
        let result = coordinator.propose_system_state(&handle, frame, NOW);
        if case == "filed" {
            let proposal = result.expect("file system state proposal");
            assert_eq!(proposal.id, ID);
            assert_eq!(proposal.target_row_id, TARGET);
            assert_eq!(proposal.justification.as_deref(), Some("audit integrity"));
            assert_eq!(proposal.candidate_state, 0);
            assert_eq!(proposal.lattice_anchor.udc_code, "005");
            assert_eq!(proposal.adjective_bitmap, 1);
            assert_eq!(proposal.operational_bitmap, 536_871_303);
            assert_eq!(proposal.provenance_bitmap, 0);
            assert_eq!(proposal.filed_at, NOW);
            assert_eq!(proposal.state(), State::Pending);
            assert_eq!(proposal.proposal_kind(), ProposalKind::RecordObservation);
            assert_eq!(proposal.target_object_type(), ProposalTargetObjectType::SystemState);
            assert_eq!(proposal.confirmation_source(), ProposalConfirmationSource::Human);
            assert_eq!(proposal.generated_by_class(), ProposalGeneratedByClass::DreamingDaemon);
            assert_eq!(proposal.confidence_bucket(), ProposalConfidenceBucket::High);
            assert_eq!(store.get_proposal(ID).unwrap(), Some(proposal.clone()));
            assert_eq!(coordinator.estate_for(&handle).unwrap().all_proposals().unwrap(), vec![proposal]);
        } else {
            match case {
                "quiesced" | "draining" => assert!(matches!(result, Err(VerbDispatchError::EstateQuiesced { .. })), "{case}") ,
                "stale" => assert!(matches!(result, Err(VerbDispatchError::EstateNotOpen { .. })), "{case}"),
                "duplicate" => assert!(matches!(result, Err(VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { class: persistence_kit::StorageErrorClass::DuplicateKey, .. }))), "{case}"),
                _ => assert!(matches!(result, Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { .. }))), "{case}"),
            }
            assert_eq!(store.all_proposals().unwrap(), proposals_before, "{case}");
            if case != "stale" {
                assert_eq!(coordinator.estate_for(&handle).unwrap().all_proposals().unwrap(), proposals_before, "{case}");
            }
        }
        assert_eq!(store.all_drawers().unwrap(), drawers_before, "{case}");
    }
}

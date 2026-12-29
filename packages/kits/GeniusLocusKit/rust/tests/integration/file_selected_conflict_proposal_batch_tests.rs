use std::sync::Arc;

use genius_locus_kit::brain::conflict_projection_sweep::pair_key;
use genius_locus_kit::coordinator::{
    ConflictProposalBatchOutcome, EstateCoordinator, SelectedConflictProposal,
};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::{conflict_proposal_digests, DrawerStore, FiledConflictProposalOutcome};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, MutationKind};
use locus_kit::tunnel_operational::TunnelKind;

/// The suite's instant, epoch milliseconds: the Swift twin's `now`,
/// `Date(timeIntervalSince1970: 1_700_000_000)` (FileSelectedConflictProposalBatchTests).
const CAPTURE_NOW: i64 = 1_700_000_000_000;
/// The filing instant, 60 s after the captures: the Swift twin's `fileInstant`.
const CALLER_NOW: i64 = 1_700_000_060_000;
const RENEWAL: &str = "tier3:value_divergence@1";

fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(CAPTURE_NOW, None).unwrap());
    let handle = coordinator
        .open_with_federation(store, OwnerCredentials::new("owner"), 0, 100, true)
        .expect("open");
    (coordinator, handle)
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, content: &str) -> Drawer {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coordinator.capture(handle, frame, CAPTURE_NOW).expect("capture")
}

fn selection(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    source: &Drawer,
    target: &Drawer,
    replay: &str,
) -> SelectedConflictProposal {
    let estate = coordinator.estate_for(handle).unwrap();
    let source = estate.get_drawer(&source.id).unwrap().expect("source");
    let target = estate.get_drawer(&target.id).unwrap().expect("target");
    let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, 3, RENEWAL);
    SelectedConflictProposal {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key: pair_key(&source.id, &target.id),
        tier: 3,
        renewal_identity: RENEWAL.into(),
        label: RENEWAL.into(),
        replay_identity: replay.into(),
        source_digest,
        evidence_digest,
    }
}

fn contradiction_ids(coordinator: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    let mut ids: Vec<_> = coordinator
        .estate_for(handle)
        .unwrap()
        .all_tunnels()
        .unwrap()
        .into_iter()
        .filter(|tunnel| tunnel.kind == TunnelKind::Contradicts)
        .map(|tunnel| tunnel.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn batch_files_atomically() {
    let (coordinator, handle) = open_one();
    let a = capture(&coordinator, &handle, "the api timeout is 30 seconds");
    let b = capture(&coordinator, &handle, "the api timeout is 90 seconds");
    let c = capture(&coordinator, &handle, "the retry limit is 3");
    let d = capture(&coordinator, &handle, "the retry limit is 7");
    let selected = [
        selection(&coordinator, &handle, &a, &b, "aria-v2:first"),
        selection(&coordinator, &handle, &c, &d, "aria-v2:second"),
    ];
    let outcome = coordinator
        .file_selected_conflict_proposal_batch(&handle, &selected, CALLER_NOW)
        .expect("file batch");
    let ConflictProposalBatchOutcome::Filed(outcomes) = outcome else {
        panic!("expected filed batch, got {outcome:?}");
    };
    let [
        FiledConflictProposalOutcome::Created { tunnel_id: first, lifecycle: first_lifecycle },
        FiledConflictProposalOutcome::Created { tunnel_id: second, lifecycle: second_lifecycle },
    ] = outcomes.as_slice() else {
        panic!("expected two created outcomes, got {outcomes:?}");
    };
    assert_eq!(first_lifecycle, "proposed");
    assert_eq!(second_lifecycle, "proposed");
    assert_ne!(first, second);
    let mut expected_ids = vec![first.clone(), second.clone()];
    expected_ids.sort();
    assert_eq!(contradiction_ids(&coordinator, &handle), expected_ids);
    let estate = coordinator.estate_for(&handle).unwrap();
    for (id, source, target) in [(first, &a.id, &b.id), (second, &c.id, &d.id)] {
        let tunnel = estate.get_tunnel(id).unwrap().expect("filed tunnel");
        assert_eq!(tunnel.source_drawer_id.as_ref(), Some(source));
        assert_eq!(tunnel.target_drawer_id.as_ref(), Some(target));
        assert_eq!(tunnel.filed_at, CALLER_NOW);
    }
}

#[test]
fn stale_input_files_nothing() {
    let (coordinator, handle) = open_one();
    let a = capture(&coordinator, &handle, "the api timeout is 30 seconds");
    let b = capture(&coordinator, &handle, "the api timeout is 90 seconds");
    let c = capture(&coordinator, &handle, "the retry limit is 3");
    let d = capture(&coordinator, &handle, "the retry limit is 7");
    let selected = [
        selection(&coordinator, &handle, &a, &b, "aria-v2:first"),
        selection(&coordinator, &handle, &c, &d, "aria-v2:second"),
    ];
    coordinator
        .mutate_at(&handle, &d.id, MutationKind::SetSubject("The retry limit changed.".into()), None, CAPTURE_NOW)
        .expect("change stored material");
    assert_eq!(
        coordinator.file_selected_conflict_proposal_batch(&handle, &selected, CALLER_NOW).unwrap(),
        ConflictProposalBatchOutcome::Stale {
            index: 1,
            source_drawer_id: c.id,
            target_drawer_id: d.id,
        }
    );
    assert!(contradiction_ids(&coordinator, &handle).is_empty());
}

#[test]
fn duplicate_pair_answers_existing() {
    for second_replay in ["aria-v2:first", "aria-v2:second"] {
        let (coordinator, handle) = open_one();
        let a = capture(&coordinator, &handle, "the api timeout is 30 seconds");
        let b = capture(&coordinator, &handle, "the api timeout is 90 seconds");
        let selected = [
            selection(&coordinator, &handle, &a, &b, "aria-v2:first"),
            selection(&coordinator, &handle, &a, &b, second_replay),
        ];
        let outcome = coordinator
            .file_selected_conflict_proposal_batch(&handle, &selected, CALLER_NOW)
            .expect("file duplicate batch");
        let ConflictProposalBatchOutcome::Filed(outcomes) = outcome else {
            panic!("expected filed batch, got {outcome:?}");
        };
        let [
            FiledConflictProposalOutcome::Created { tunnel_id: first, lifecycle: first_lifecycle },
            FiledConflictProposalOutcome::Existing { tunnel_id: second, lifecycle: second_lifecycle },
        ] = outcomes.as_slice() else {
            panic!("expected created then existing, got {outcomes:?}");
        };
        assert_eq!(first_lifecycle, "proposed");
        assert_eq!(second_lifecycle, "proposed");
        assert_eq!(first, second);
        assert_eq!(contradiction_ids(&coordinator, &handle), vec![first.clone()]);
    }
}

#[test]
fn empty_batch_files_nothing() {
    let (coordinator, handle) = open_one();
    assert_eq!(
        coordinator.file_selected_conflict_proposal_batch(&handle, &[], CALLER_NOW).unwrap(),
        ConflictProposalBatchOutcome::Filed(vec![])
    );
    assert!(contradiction_ids(&coordinator, &handle).is_empty());
}

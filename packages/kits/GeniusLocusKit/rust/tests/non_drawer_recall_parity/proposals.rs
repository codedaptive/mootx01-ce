// codechi:test zit
use genius_locus_kit::{
    EstateCoordinator, ProposeFrame, SchedulerProposalKind as ProposalKind, VerbDispatchError,
};

use super::support::{capture_drawer, open_one, unregistered_handle, NOW};

// ---------------------------------------------------------------------------
// MARK: - recall_proposals
// ---------------------------------------------------------------------------

/// A proposal created via `propose` appears in `recall_proposals`.
///
/// Mirrors the round-trip pattern in Swift KGFactVerbTests:
/// write a fact through the write surface, then read it back through the
/// recall surface and assert field parity.
///
/// B-10a: recall_proposals is an internal read and writes no trace rows.
#[test]
fn recall_proposals_returns_filed_proposal() {
    let (coord, handle) = open_one();

    // Create a target drawer for the proposal.
    let drawer_id = capture_drawer(&coord, &handle, "proposal-target");

    let frame = ProposeFrame {
        target: drawer_id.clone(),
        kind: ProposalKind::Amend,
        justification: Some("test justification".to_string()),
    };
    let proposal = coord
        .propose(&handle, frame, NOW)
        .expect("propose should succeed with a valid target drawer");

    // The proposal must appear in the recall surface.
    let proposals = coord
        .recall_proposals(&handle)
        .expect("recall_proposals should succeed");

    assert_eq!(proposals.len(), 1, "exactly one proposal in a fresh estate after one propose call");
    assert_eq!(proposals[0].id, proposal.id, "round-trip id must match");
}

/// Multiple proposals all appear in recall_proposals, ordered by filed_at ascending.
///
/// Swift parity: recallProposals delegates to Estate.allProposals which sorts
/// by filedAt ascending. Two proposals filed at the same timestamp are returned
/// in insertion order (stable sort, substrate guarantee).
#[test]
fn recall_proposals_returns_all_proposals_ordered() {
    let (coord, handle) = open_one();

    let d1 = capture_drawer(&coord, &handle, "target-a");
    let d2 = capture_drawer(&coord, &handle, "target-b");

    let p1 = coord
        .propose(
            &handle,
            ProposeFrame { target: d1.clone(), kind: ProposalKind::Amend, justification: None },
            NOW,
        )
        .expect("propose p1");
    let p2 = coord
        .propose(
            &handle,
            ProposeFrame { target: d2.clone(), kind: ProposalKind::Amend, justification: None },
            NOW + 1,
        )
        .expect("propose p2");

    let proposals = coord
        .recall_proposals(&handle)
        .expect("recall_proposals");

    assert_eq!(proposals.len(), 2);
    // filed_at ascending: p1 (NOW) before p2 (NOW+1).
    assert_eq!(proposals[0].id, p1.id, "earlier proposal is first");
    assert_eq!(proposals[1].id, p2.id, "later proposal is second");
}

/// recall_proposals on a fresh estate returns an empty vec (not an error).
///
/// CO-13 promoted: the original CO-13 unit test verified Ok(empty vec); this
/// integration-level test confirms the same posture after the implementation
/// was promoted from stub to live.
#[test]
fn recall_proposals_empty_on_fresh_estate() {
    let (coord, handle) = open_one();
    let proposals = coord
        .recall_proposals(&handle)
        .expect("recall_proposals should succeed on fresh estate");
    assert!(proposals.is_empty(), "fresh estate has no proposals");
}

/// recall_proposals on a closed handle raises EstateNotOpen.
///
/// Handle validation runs before any verb dispatch — mirrors Swift
/// `GeniusLocusKitError.estateNotOpen` propagation.
#[test]
fn recall_proposals_stale_handle_raises_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord.recall_proposals(&bad_handle).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "stale handle must raise EstateNotOpen, got: {err:?}"
    );
}

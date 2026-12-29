// codechi:test rit
//! Selected contradiction proposals: filing, replay, staleness and decline history.
use super::*;
use super::support::*;

const SELECTED_RENEWAL: &str = "tier3:value_divergence@1";

// ── Selected contradiction proposals ──

fn selected_pair(coord: &EstateCoordinator, h: &EstateHandle) -> (Drawer, Drawer) {
    let a = coord.capture(h, cap_frame("the api timeout is 30 seconds"), NOW).expect("capture a");
    let b = coord.capture(h, cap_frame("the api timeout is 90 seconds"), NOW).expect("capture b");
    (a, b)
}

/// A selection bound to the drawers as they are stored right now: both
/// rows are re-read and digested the way the lower filer recomputes them.
fn selected_proposal(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    pair: (&str, &str),
    replay_identity: &str,
) -> SelectedConflictProposal {
    let estate = coord.estate_for(h).unwrap();
    let source = estate.get_drawer(pair.0).unwrap().expect("source");
    let target = estate.get_drawer(pair.1).unwrap().expect("target");
    let (source_digest, evidence_digest) =
        locus_kit::drawer_store::conflict_proposal_digests(&source, &target, 3, SELECTED_RENEWAL);
    SelectedConflictProposal {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key: crate::brain::conflict_projection_sweep::pair_key(&source.id, &target.id),
        tier: 3,
        renewal_identity: SELECTED_RENEWAL.to_string(),
        label: SELECTED_RENEWAL.to_string(),
        replay_identity: replay_identity.to_string(),
        source_digest,
        evidence_digest,
    }
}

fn created_tunnel_id(outcome: &ConflictProposalBatchOutcome) -> String {
    match outcome {
        ConflictProposalBatchOutcome::Filed(outcomes) => match outcomes.as_slice() {
            [locus_kit::drawer_store::FiledConflictProposalOutcome::Created { tunnel_id, lifecycle }] => {
                assert_eq!(lifecycle, "proposed");
                tunnel_id.clone()
            }
            other => panic!("expected one Created outcome, got {other:?}"),
        },
        other => panic!("expected Filed outcome, got {other:?}"),
    }
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn selected_proposal_files_through_fresh_digests() {
    let (coord, h) = open_one();
    let (a, b) = selected_pair(&coord, &h);
    let selection = selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-1");
    let outcomes = coord
        .file_selected_conflict_proposal_batch(&h, &[selection], CALLER_NOW)
        .expect("file");
    let tunnel_id = created_tunnel_id(&outcomes);
    let tunnel = coord.estate_for(&h).unwrap().get_tunnel(&tunnel_id).unwrap().expect("persisted");
    assert_eq!(tunnel.filed_at, CALLER_NOW, "selected proposal must file at the caller's now");
    assert_eq!(tunnel.kind, locus_kit::tunnel_operational::TunnelKind::Contradicts);
    assert!(
        tunnel.label.starts_with(&format!("{SELECTED_RENEWAL} ")),
        "label must lead with the renewal identity: {}",
        tunnel.label
    );
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn selected_proposal_exact_replay_returns_existing() {
    use locus_kit::drawer_store::FiledConflictProposalOutcome;
    let (coord, h) = open_one();
    let (a, b) = selected_pair(&coord, &h);
    let first = coord
        .file_selected_conflict_proposal_batch(
            &h,
            &[selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-1")],
            CALLER_NOW,
        )
        .expect("first filing");
    let tunnel_id = created_tunnel_id(&first);
    let replay = coord
        .file_selected_conflict_proposal_batch(
            &h,
            &[selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-1")],
            CALLER_NOW + 1,
        )
        .expect("replay");
    assert_eq!(
        replay,
        ConflictProposalBatchOutcome::Filed(vec![FiledConflictProposalOutcome::Existing {
            tunnel_id: tunnel_id.clone(),
            lifecycle: "proposed".into(),
        }]),
        "an exact replay must return the existing tunnel"
    );
    let estate = coord.estate_for(&h).unwrap();
    let contradictions = estate
        .all_tunnels()
        .unwrap()
        .into_iter()
        .filter(|t| t.kind == locus_kit::tunnel_operational::TunnelKind::Contradicts)
        .count();
    assert_eq!(contradictions, 1, "a replay must not file a second tunnel");
    let stored = estate.get_tunnel(&tunnel_id).unwrap().expect("persisted");
    assert_eq!(stored.filed_at, CALLER_NOW, "a replay must not restamp the existing tunnel");
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn selected_proposal_tombstoned_target_is_stale() {
    let (coord, h) = open_one();
    let (a, b) = selected_pair(&coord, &h);
    let selection = selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-1");
    coord
        .expunge(&h, &b.id, "gone", true, CALLER_NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");
    let outcomes = coord
        .file_selected_conflict_proposal_batch(&h, &[selection], CALLER_NOW + 1)
        .expect("file");
    assert_eq!(
        outcomes,
        ConflictProposalBatchOutcome::Stale { index: 0, source_drawer_id: a.id, target_drawer_id: b.id },
        "a tombstoned target must be stale"
    );
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn selected_proposal_decline_history_ignores_unknown_tier() {
    use locus_kit::drawer_store::FiledConflictProposalOutcome;
    use locus_kit::frames::TunnelCaptureFrame;
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
    let (coord, h) = open_one();
    let (a, b) = selected_pair(&coord, &h);
    let estate = coord.estate_for_verb(&h).unwrap();

    // A withdrawn contradiction whose label is outside the matrix families.
    let mut foreign = TunnelCaptureFrame::new(
        "Agentic Memory",
        "study",
        "Agentic Memory",
        "study",
        "hunter: value_divergence score=0.9",
        "contradiction-hunter",
    );
    foreign.source_drawer_id = Some(a.id.clone());
    foreign.target_drawer_id = Some(b.id.clone());
    foreign.kind = TunnelKind::Contradicts;
    foreign.origin_class = TunnelOriginClass::Derived;
    foreign.lifecycle = TunnelLifecycle::Proposed;
    let foreign = coord.capture_tunnel(&h, foreign, NOW).expect("foreign tunnel");
    estate.respond_to_tunnel(&foreign.id, false, "bob", None, NOW).expect("withdraw foreign");

    let first = coord
        .file_selected_conflict_proposal_batch(
            &h,
            &[selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-1")],
            CALLER_NOW,
        )
        .expect("first filing");
    let filed_id = created_tunnel_id(&first);

    // The same tier and renewal, withdrawn, settles a fresh selection.
    estate.respond_to_tunnel(&filed_id, false, "bob", None, CALLER_NOW).expect("withdraw filed");
    let second = coord
        .file_selected_conflict_proposal_batch(
            &h,
            &[selected_proposal(&coord, &h, (&a.id, &b.id), "aria-v2:test-2")],
            CALLER_NOW + 1,
        )
        .expect("second filing");
    assert_eq!(
        second,
        ConflictProposalBatchOutcome::Filed(vec![FiledConflictProposalOutcome::Settled]),
        "a same-tier same-renewal withdrawal must settle the selection"
    );
}

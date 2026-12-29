// codechi:test zit
//! The Estate forwarders, the fixed actor, and the filed_at stamp on create and replay.

use locus_kit::drawer_store::{AtomicConflictProposalBatchOutcome, AtomicConflictProposalOutcome, FiledConflictProposalOutcome};
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use super::support::{NOW, BACKENDS, open, request_for, contradiction_tunnels, describe};

/// The Estate forwards the single and the batch filer with the caller's `now`: a created
/// edge carries it, and a replay through the batch answers existing without restamping.
#[test]
fn estate_files_single_and_batch_with_now() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let estate = Estate::create(fixture.store.clone(), OwnerCredentials::new("owner"), None).unwrap();
        let candidate = request_for(&fixture, "evidence-1");
        let created = estate.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        if describe(&created) != "created" {
            failures.push(format!("{backend:?}: the single filer creates, got {}", describe(&created)));
        }
        if contradiction_tunnels(&fixture).iter().map(|t| t.filed_at).collect::<Vec<_>>() != vec![NOW + 1] {
            failures.push(format!("{backend:?}: the single filer stamps its now"));
        }
        let batch = estate.atomic_file_conflict_proposals(std::slice::from_ref(&candidate), NOW + 9).unwrap();
        match batch {
            AtomicConflictProposalBatchOutcome::Filed(items) => {
                if !matches!(items.as_slice(), [FiledConflictProposalOutcome::Existing { .. }]) {
                    failures.push(format!("{backend:?}: the one-element batch answers existing, got {items:?}"));
                }
            }
            other => failures.push(format!("{backend:?}: the one-element batch must file, got {other:?}")),
        }
        if contradiction_tunnels(&fixture).iter().map(|t| t.filed_at).collect::<Vec<_>>() != vec![NOW + 1] {
            failures.push(format!("{backend:?}: a replay through the batch is not restamped"));
        }
    }
    assert!(failures.is_empty(), "estate forwarder mismatches:\n{}", failures.join("\n"));
}

/// The filer's actor is fixed: `aria-v2-contradiction`, on both the single and the batch
/// filer.
#[test]
fn actor_is_fixed_aria_v2_contradiction() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let single = open(backend);
        single.store.atomic_file_conflict_proposal(&request_for(&single, "evidence-1"), NOW + 1).unwrap();
        let actors: Vec<String> = contradiction_tunnels(&single).into_iter().map(|t| t.added_by).collect();
        if actors != ["aria-v2-contradiction"] {
            failures.push(format!("{backend:?}: the single filer's actor is fixed, got {actors:?}"));
        }

        let batched = open(backend);
        batched.store.atomic_file_conflict_proposals(&[request_for(&batched, "evidence-1")], NOW + 1).unwrap();
        let actors: Vec<String> = contradiction_tunnels(&batched).into_iter().map(|t| t.added_by).collect();
        if actors != ["aria-v2-contradiction"] {
            failures.push(format!("{backend:?}: the batch filer's actor is fixed, got {actors:?}"));
        }
    }
    assert!(failures.is_empty(), "actor mismatches:\n{}", failures.join("\n"));
}

/// A created edge is stamped with the caller's now. A replay answers existing with the
/// stored tunnel, keeps its filed_at, and writes nothing. A batch's created edge takes
/// the batch now.
#[test]
fn filed_at_follows_now_and_replay_is_not_restamped() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let candidate = request_for(&fixture, "evidence-1");
        let first = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = first else {
            failures.push(format!("{backend:?}: the first filing must create"));
            continue;
        };
        let stamped = contradiction_tunnels(&fixture).into_iter().find(|t| t.id == tunnel_id).map(|t| t.filed_at);
        if stamped != Some(NOW + 1) {
            failures.push(format!("{backend:?}: a created edge is stamped with now, got {stamped:?}"));
        }
        let replay = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 9).unwrap();
        if replay != (AtomicConflictProposalOutcome::Existing { tunnel_id: tunnel_id.clone(), lifecycle: "proposed".to_owned() }) {
            failures.push(format!("{backend:?}: the second filing replays, got {replay:?}"));
        }
        let kept = contradiction_tunnels(&fixture).into_iter().find(|t| t.id == tunnel_id).map(|t| t.filed_at);
        if kept != Some(NOW + 1) || contradiction_tunnels(&fixture).len() != 1 {
            failures.push(format!("{backend:?}: a replay keeps the stored filed_at and writes nothing, got {kept:?}"));
        }

        let batched = open(backend);
        let pair = [request_for(&batched, "evidence-1"), request_for(&batched, "evidence-2")];
        let outcome = batched.store.atomic_file_conflict_proposals(&pair, NOW + 7).unwrap();
        match outcome {
            AtomicConflictProposalBatchOutcome::Filed(items) => {
                if !matches!(items.as_slice(), [FiledConflictProposalOutcome::Created { .. }, FiledConflictProposalOutcome::Existing { .. }]) {
                    failures.push(format!("{backend:?}: the batch files created then existing, got {items:?}"));
                }
            }
            other => failures.push(format!("{backend:?}: the batch must file, got {other:?}")),
        }
        let batch_stamps: Vec<i64> = contradiction_tunnels(&batched).iter().map(|t| t.filed_at).collect();
        if batch_stamps != vec![NOW + 7] {
            failures.push(format!("{backend:?}: the batch's created edge takes the batch now, got {batch_stamps:?}"));
        }
    }
    assert!(failures.is_empty(), "filed_at mismatches:\n{}", failures.join("\n"));
}

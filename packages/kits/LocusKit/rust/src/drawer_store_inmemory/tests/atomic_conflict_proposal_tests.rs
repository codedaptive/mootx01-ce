// codechi:test rit
//! The atomic conflict proposal: endpoints through chests, revalidation and replay, a stale hunt pair, a malformed endpoint.
//! It stays over 150 lines: one symbol's tests (`atomic_file_conflict_proposal`), under 300 (small-files rule 4).
use super::*;

// -----------------------------------------------------------------
// The atomic conflict proposal
// -----------------------------------------------------------------

#[test]
fn atomic_conflict_proposal_resolves_endpoints_through_chests() {
    // ADR-026: evidence filed in a chest still names its room and wing.
    use crate::drawer_store::{
        conflict_proposal_digests, AtomicConflictProposalOutcome,
        AtomicConflictProposalRequest,
    };
    fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
        false
    }
    let store = open_store();
    let source_id = tid("chest-conflict-source");
    let target_id = tid("chest-conflict-target");
    let mut source = sample_drawer_with_nodes(&store, &source_id, "memory", "source", "the service is enabled");
    let mut target = sample_drawer_with_nodes(&store, &target_id, "memory", "source", "the service is not enabled");
    source.udc_code = "001".to_owned();
    target.udc_code = "001".to_owned();
    let nodes = crate::node_store::NodeStore::new(crate::drawer_store::DrawerStore::storage(&store).unwrap(), None);
    let room_id = Uuid::parse_str(&source.parent_node_id).unwrap();
    let chest = nodes.create_chest(room_id, &"0".repeat(128), NOW).unwrap();
    source.parent_node_id = chest.id.to_string();
    target.parent_node_id = chest.id.to_string();
    store.add_drawer(&source, NOW).unwrap();
    store.add_drawer(&target, NOW).unwrap();
    let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, 2, "tier2:negation@1");
    let request = AtomicConflictProposalRequest {
        source_drawer_id: source_id.clone(), target_drawer_id: target_id.clone(),
        pair_key: conflict_pair_key(&source_id, &target_id),
        tier: 2, renewal_identity: "tier2:negation@1".to_owned(),
        label: "tier2:negation@1".to_owned(), replay_identity: "aria-v2:test-replay".to_owned(),
        source_digest, evidence_digest,
        decline_suppresses: never_suppress,
    };
    match store.atomic_file_conflict_proposal(&request, NOW + 1).unwrap() {
        AtomicConflictProposalOutcome::Created { .. } => {}
        other => panic!("expected a new proposed tunnel, got {other:?}"),
    }
    let tunnel = store.all_tunnels().unwrap().pop().unwrap();
    assert_eq!((tunnel.source_wing, tunnel.source_room), ("memory".to_owned(), "source".to_owned()));
    assert_eq!((tunnel.target_wing, tunnel.target_room), ("memory".to_owned(), "source".to_owned()));
}

#[test]
fn atomic_conflict_proposal_revalidates_and_replays_the_actual_tunnel() {
    use crate::drawer_store::{
        conflict_proposal_digests, AtomicConflictProposalOutcome,
        AtomicConflictProposalRequest,
    };

    fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
        false
    }

    let store = open_store();
    let source_id = tid("atomic-conflict-source");
    let target_id = tid("atomic-conflict-target");
    let mut source = sample_drawer_with_nodes(
        &store, &source_id, "memory", "source", "the service is enabled",
    );
    source.udc_code = "001".to_owned();
    let mut target = sample_drawer_with_nodes(
        &store, &target_id, "memory", "target", "the service is not enabled",
    );
    target.udc_code = "001".to_owned();
    store.add_drawer(&source, NOW).unwrap();
    store.add_drawer(&target, NOW).unwrap();
    let (source_digest, evidence_digest) =
        conflict_proposal_digests(&source, &target, 2, "tier2:negation@1");
    let request = || AtomicConflictProposalRequest {
        source_drawer_id: source_id.clone(), target_drawer_id: target_id.clone(),
        pair_key: conflict_pair_key(&source_id, &target_id),
        tier: 2, renewal_identity: "tier2:negation@1".to_owned(),
        label: "tier2:negation@1".to_owned(), replay_identity: "aria-v2:test-replay".to_owned(),
        source_digest: source_digest.clone(), evidence_digest: evidence_digest.clone(),
        decline_suppresses: never_suppress,
    };

    let created = store.atomic_file_conflict_proposal(&request(), NOW + 1).unwrap();
    let tunnel_id = match created {
        AtomicConflictProposalOutcome::Created { tunnel_id, lifecycle } => {
            assert_eq!(lifecycle, "proposed");
            tunnel_id
        }
        other => panic!("expected new proposed tunnel, got {other:?}"),
    };
    assert_eq!(store.all_tunnels().unwrap().len(), 1);
    let tunnel = store.all_tunnels().unwrap().pop().unwrap();
    assert_eq!((tunnel.source_wing, tunnel.source_room), ("memory".to_owned(), "source".to_owned()));
    assert_eq!((tunnel.target_wing, tunnel.target_room), ("memory".to_owned(), "target".to_owned()));

    let replay = store.atomic_file_conflict_proposal(&request(), NOW + 2).unwrap();
    assert_eq!(
        replay,
        AtomicConflictProposalOutcome::Existing {
            tunnel_id,
            lifecycle: "proposed".to_owned(),
        }
    );
    assert_eq!(store.all_tunnels().unwrap().len(), 1);
}

#[test]
fn atomic_conflict_proposal_hunt_selected_then_withdrawn_is_stale_without_an_edge() {
    use crate::drawer_store::{
        conflict_proposal_digests, AtomicConflictProposalRequest,
    };

    fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
        false
    }

    let store = open_store();
    let source_id = tid("atomic-conflict-withdrawn-source");
    let target_id = tid("atomic-conflict-withdrawn-target");
    let source = sample_drawer_with_nodes(
        &store, &source_id, "memory", "source", "the service is enabled",
    );
    let target = sample_drawer_with_nodes(
        &store, &target_id, "memory", "target", "the service is not enabled",
    );
    store.add_drawer(&source, NOW).unwrap();
    store.add_drawer(&target, NOW).unwrap();

    // A withdrawal after selection changes the digest-bound bitmap and
    // removes write authority. Filing must neither replay nor insert an edge.
    let (source_digest, evidence_digest) =
        conflict_proposal_digests(&source, &target, 2, "tier2:negation@1");
    let request = AtomicConflictProposalRequest {
        source_drawer_id: source_id.clone(),
        target_drawer_id: target_id.clone(),
        pair_key: conflict_pair_key(&source_id, &target_id),
        tier: 2,
        renewal_identity: "tier2:negation@1".to_owned(),
        label: "tier2:negation@1".to_owned(),
        replay_identity: "aria-v2:withdrawn-selection".to_owned(),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    };
    store
        .mutate_state(
            &source_id,
            State::Withdrawn,
            RowVerb::Retract,
            "test",
            None,
            NOW + 1,
        )
        .unwrap();

    let outcome = store
        .atomic_file_conflict_proposal(&request, NOW + 2)
        .unwrap();
    assert_eq!(
        outcome,
        crate::drawer_store::AtomicConflictProposalOutcome::Stale,
        "withdrawn hunt-selected evidence must be stale"
    );
    assert!(
        store.all_tunnels().unwrap().is_empty(),
        "withdrawn hunt-selected evidence must not create a contradiction edge"
    );
}

#[test]
fn atomic_conflict_proposal_malformed_room_endpoint_is_rejected_without_an_edge() {
    use crate::drawer_store::{
        conflict_proposal_digests, AtomicConflictProposalRequest,
    };

    fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
        false
    }

    let store = open_store();
    let source_id = tid("atomic-conflict-malformed-room-source");
    let target_id = tid("atomic-conflict-malformed-room-target");
    let source = sample_drawer_with_nodes(
        &store, &source_id, "memory", "source", "the service is enabled",
    );
    let target = sample_drawer_with_nodes(
        &store, &target_id, "memory", "target", "the service is not enabled",
    );
    store.add_drawer(&source, NOW).unwrap();
    store.add_drawer(&target, NOW).unwrap();
    let (source_digest, evidence_digest) =
        conflict_proposal_digests(&source, &target, 2, "tier2:negation@1");
    let request = AtomicConflictProposalRequest {
        pair_key: conflict_pair_key(&source_id, &target_id),
        source_drawer_id: source_id,
        target_drawer_id: target_id,
        tier: 2,
        renewal_identity: "tier2:negation@1".to_owned(),
        label: "tier2:negation@1".to_owned(),
        replay_identity: "aria-v2:malformed-room".to_owned(),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    };

    let mut malformed_room = BTreeMap::new();
    malformed_room.insert("depth".to_owned(), TypedValue::Int(1));
    let updated = store
        .storage()
        .row_store()
        .update(
            T_NODES,
            malformed_room,
            &StoragePredicate::Eq(
                Column::new(T_NODES, "id"),
                TypedValue::Text(source.parent_node_id.clone()),
            ),
        )
        .unwrap();
    assert_eq!(updated, 1, "fixture must corrupt exactly the source room role");

    let outcome = store
        .atomic_file_conflict_proposal(&request, NOW + 1)
        .unwrap();
    assert_eq!(
        outcome,
        crate::drawer_store::AtomicConflictProposalOutcome::Stale,
        "malformed source room must reject filing as stale"
    );
    assert!(
        store.all_tunnels().unwrap().is_empty(),
        "malformed source room must not create a contradiction edge"
    );
}

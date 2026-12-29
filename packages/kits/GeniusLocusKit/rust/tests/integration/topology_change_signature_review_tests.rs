use std::sync::Arc;

use super::node_tree_support::open;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use genius_locus_kit::brain::tiered_contradiction_search::ContradictionTier;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use substrate_types::fingerprint256::Fingerprint256;
use synapsekit::VectorStore;

fn proposed_tunnel() -> (EstateCoordinator, EstateHandle, String) {
    let (mut coordinator, handle) = open();
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).unwrap();
    let vectors = Arc::new(VectorStore::new(storage, None));
    coordinator.register_vector_store(&handle, vectors.clone());
    let now = 1_700_000_000_000;
    let fingerprint = Fingerprint256::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD);
    for text in ["the api timeout is 30 seconds", "the api timeout is 90 seconds"] {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "review-ladder-tests",
            LatticeAnchor::udc("004"), "review-ladder-tests", "minilm-v6");
        frame.event_time = Some(now);
        let drawer = coordinator.capture(&handle, frame, now).unwrap();
        vectors.add_vector(&drawer.id, &fingerprint, "minilm-v6", "1.0", now).unwrap();
    }
    let report = coordinator.propose_conflict_tunnels(&handle, "minilm-v6", 50, 10, 1_750_000_000_000).unwrap();
    (coordinator, handle, report.proposed_tier3_ids[0].clone())
}

#[test]
fn first_endorsement_changes_signature() {
    let (coordinator, handle, id) = proposed_tunnel();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,0,0,1,0,0,3,0");
    coordinator.endorse_tunnel(&handle, &id, "reviewer-a", ContradictionTier::LexicalValue, 1_750_000_000_000).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,1,0,1,0,0,3,0");
}

#[test]
fn objection_after_endorsement_changes_signature() {
    let (coordinator, handle, id) = proposed_tunnel();
    coordinator.endorse_tunnel(&handle, &id, "reviewer-a", ContradictionTier::LexicalValue, 1_750_000_000_000).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,1,0,1,0,0,3,0");
    coordinator.object_to_tunnel(&handle, &id, "reviewer-b", ContradictionTier::LexicalValue, 1_750_000_000_000).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,1,1,1,0,0,3,0");
}

#[test]
fn objection_without_endorsement_changes_signature() {
    let (coordinator, handle, id) = proposed_tunnel();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,0,0,1,0,0,3,0");
    coordinator.object_to_tunnel(&handle, &id, "reviewer-b", ContradictionTier::LexicalValue, 1_750_000_000_000).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,0,0,0,0,1,3,0");
}

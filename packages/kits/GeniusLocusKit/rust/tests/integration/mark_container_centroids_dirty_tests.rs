//! Swift twin: `MarkContainerCentroidsDirtyTests`.
use std::sync::Arc;

use genius_locus_kit::{CentroidDirtyMarkerRival::{Clean, Dirty}, EstateCoordinator};
use locus_kit::adjectives::State;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, MutationKind};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::{SpanVectorInput, VectorStore};
use uuid::Uuid;

/// The suite's one instant, epoch milliseconds: the Swift twin's
/// `Date(timeIntervalSince1970: 1_800_000_000)`.
const NOW: i64 = 1_800_000_000_000;
/// The instant the verbs under test run at: one millisecond after the settle at `NOW`.
const VERB_NOW: i64 = NOW + 1;

#[test]
fn mark_container_centroids_dirty_after_committed_verbs() {
    let cases = [
        ("mutate_dirty", vec![Dirty; 16]),
        ("withdraw_dirty", vec![Dirty; 16]),
        ("reanchor_dirty", vec![Dirty; 16]),
        // Each of the three lost folds consumes one Dirty rival in its inner mark.
        // Clean then races the final mark, which must retry rather than accept it.
        ("mutate_clean", vec![Dirty, Dirty, Dirty, Clean]),
    ];
    let mut failures = Vec::new();
    for (name, rivals) in cases {
        let mut coordinator = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let handle = coordinator.open(store, OwnerCredentials::new("centroid-race"), 0, 100).unwrap();
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
            Uuid::new_v4(), BackendConfiguration::InMemory)));
        let vectors = Arc::new(VectorStore::open(storage).unwrap());
        coordinator.register_vector_store(&handle, vectors.clone());
        let estate = coordinator.estate_for(&handle).unwrap();
        let mut ids = Vec::new();
        let mut destination = String::new();
        for (i, room) in ["source", "source", "source", "destination"].into_iter().enumerate() {
            let text = format!("centroid race source number {i} with enough words to encode");
            let mut frame = CaptureFrame::new(&text, CaptureChannel::Typed, room,
                LatticeAnchor::udc("000"), "centroid-race", "test");
            frame.wing = Some("engineering".into());
            let drawer = estate.capture(frame, NOW).unwrap();
            if room == "destination" { destination = drawer.parent_node_id.clone(); }
            vectors.write_span_vectors(&drawer.id, "race-model", "1.0", &[SpanVectorInput {
                index: 0, int8: vec![10, 20], scale: 0.1, start_word: 0, end_word: 8,
                content_version: genius_locus_kit::span_content_version::span_content_version(&text),
            }], NOW).unwrap();
            ids.push(drawer.id);
        }
        coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &ids, NOW).unwrap();
        coordinator.settle_container_centroids(&handle, NOW).unwrap();
        assert!(!coordinator.container_centroids_owed(&handle).unwrap(), "{name}: settled setup");

        coordinator.force_centroid_commit_losses_for_tests(3);
        coordinator.force_centroid_dirty_marker_rivals_for_tests(&rivals);
        let result = match name {
            "mutate_dirty" | "mutate_clean" => coordinator.mutate_at(&handle, &ids[0], MutationKind::Contest, None, VERB_NOW),
            "withdraw_dirty" => coordinator.withdraw(&handle, &ids[0], Some("obsolete"), VERB_NOW),
            "reanchor_dirty" => coordinator.reanchor_at(&handle, &ids[0], Some("destination"), Some("engineering"), None, VERB_NOW),
            _ => unreachable!(),
        };
        let drawer = estate.drawer_by_id(&ids[0]).unwrap().unwrap();
        let mut row_failures = Vec::new();
        if let Err(error) = result { row_failures.push(format!("verb returned {error:?}")); }
        match name {
            "mutate_dirty" | "mutate_clean" if drawer.state() != State::Contested =>
                row_failures.push(format!("state was {:?}, expected Contested", drawer.state())),
            "withdraw_dirty" if drawer.state() != State::Withdrawn =>
                row_failures.push(format!("state was {:?}, expected Withdrawn", drawer.state())),
            "reanchor_dirty" if drawer.parent_node_id != destination =>
                row_failures.push("drawer was not moved to destination room".into()),
            _ => {}
        }
        if !coordinator.container_centroids_owed(&handle).unwrap() {
            row_failures.push("centroids were not owed".into());
        }
        if row_failures.is_empty() {
            eprintln!("{name}: PASS");
        } else {
            failures.push(format!("{name}: {}", row_failures.join(", ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

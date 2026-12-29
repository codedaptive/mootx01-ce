// codechi:test rit
// contradiction_chest_lane.rs
//
// ADR-027 D2: with `chest_contradiction_candidates` on, the contradiction
// hunt pairs each probe with every live drawer of its container, so pairs
// the lexical lane never surfaces are still screened. Twin of the Swift
// `chestLanePairsContainerMates`.

use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000;

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, "study", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1")
}

#[test]
fn chest_lane_pairs_container_mates() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    coord.register_vector_store(&h, corpus.shared_vector_store());
    register_attached(&mut coord, &h, Arc::clone(&corpus));

    // The hunt reads the explicitly indexed corpus text and container membership, not SSC facts.
    let estate = coord.estate_for(&h).unwrap();
    let a = estate.capture(cap_frame("the api timeout is 30 seconds"), NOW).expect("capture");
    let b = estate.capture(cap_frame("the api timeout is 90 seconds"), NOW).expect("capture");
    let filler = estate.capture(cap_frame("grocery list apples and oranges"), NOW).expect("capture");
    for d in [&a, &b, &filler] {
        assert!(corpus.index_content(&d.id, NOW * 1000).expect("index"), "captured drawer {} must index", d.id);
    }

    let off = coord.hunt_contradictions(&h, "test-embed-v1", 64, None, 64, NOW).expect("hunt");
    assert!(off.vector_store_available);
    assert_eq!(off.pairs_screened, 1, "the lexical lane pairs only the two timeout drawers");

    coord
        .provision_preference(&h, EstatePreferenceKey::ChestContradictionCandidates, EstatePreferenceValue::On, 0)
        .expect("provision");
    let on = coord.hunt_contradictions(&h, "test-embed-v1", 64, None, 64, NOW + 1).expect("hunt");
    // Three pairs in the container: the settled timeout pair is deduplicated,
    // the two filler pairs the lexical lane never surfaced are screened.
    assert_eq!(on.deduplicated, 1, "the timeout pair was settled by the first pass");
    assert_eq!(on.pairs_screened, 2, "the container-mate pairs are screened");
    assert!(on.proposed.is_empty());
}

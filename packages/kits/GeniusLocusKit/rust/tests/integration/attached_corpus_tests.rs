use std::sync::Arc;

use corpus_kit::{
    CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::{attached_corpus, register_attached};

const NOW: i64 = 1_700_000_100;

fn estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("attached-owner"), 0, 100)
        .expect("open estate");
    (coord, handle)
}

fn capture(coord: &EstateCoordinator, handle: &EstateHandle, content: &str) -> Drawer {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "attached-room",
        LatticeAnchor::udc("000"),
        "attached-tests",
        "test-model-v1",
    );
    coord.capture(handle, frame, NOW).expect("capture drawer")
}

#[test]
fn attached_engine_reports_attached_whole_content() {
    let (coord, handle) = estate();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    let mode = corpus.engine_mode();
    assert_eq!(mode.mode(), CorpusOperatingMode::Attached);
    assert_eq!(mode.index_unit(), CorpusIndexUnitPolicy::WholeContent);
}

#[test]
fn captured_drawers_are_indexed_and_recalled_by_their_words() {
    let (coord, handle) = estate();
    let first = capture(&coord, &handle, "quasar");
    let second = capture(&coord, &handle, "tamarind");
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);

    assert!(corpus.index_content(&first.id, NOW).unwrap());
    assert!(corpus.index_content(&second.id, NOW).unwrap());
    assert!(corpus.recall("quasar", 10).unwrap().iter().any(|hit| hit.id == first.id));
    let second_hits = corpus.recall("tamarind", 10).unwrap();
    assert!(second_hits.iter().any(|hit| hit.id == second.id));
    // Recall fuses the vector lane, which returns every indexed drawer, so the
    // first drawer may appear; the word's own drawer must rank first.
    assert_eq!(second_hits.first().map(|hit| hit.id.as_str()), Some(second.id.as_str()));
}

#[test]
fn indexing_a_missing_drawer_returns_false() {
    let (coord, handle) = estate();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    assert!(!corpus.index_content("not-a-drawer", NOW).unwrap());
}

#[test]
fn attached_engine_refuses_ingest() {
    let (coord, handle) = estate();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    assert!(matches!(corpus.ingest("text", "x", NOW), Err(CorpusKitError::AttachedModeViolation(_))));
}

#[test]
fn fresh_attached_engine_recalls_index_from_estate_storage() {
    let (coord, handle) = estate();
    let drawer = capture(&coord, &handle, "saffron");
    let first = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    assert!(first.index_content(&drawer.id, NOW).unwrap());
    let second = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    assert!(second.recall("saffron", 10).unwrap().iter().any(|hit| hit.id == drawer.id));
}

#[test]
fn register_attached_registers_the_same_engine() {
    let (mut coord, handle) = estate();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(&mut coord, &handle, Arc::clone(&corpus));
    let registered = coord.corpus_for(&handle).expect("registered corpus");
    assert!(Arc::ptr_eq(&registered, &corpus));
}

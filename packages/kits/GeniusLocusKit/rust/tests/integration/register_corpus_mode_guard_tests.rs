use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig};
use genius_locus_kit::coordinator::{EstateCoordinator, GeniusLocusKitError, VerbDispatchError};
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallLane, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::attached_corpus;

const NOW: i64 = 1_700_000_100;

/// A standalone whole-content engine on separate in-memory storage: the engine
/// `register_corpus` must refuse.
fn standalone_corpus() -> Arc<CorpusContentEngine> {
    let storage = Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(
        uuid::Uuid::new_v4(),
    ));
    Arc::new(
        CorpusContentEngine::standalone_on(storage, vec![EmbeddingModelConfig::Deterministic])
            .expect("open standalone corpus"),
    )
}

#[test]
fn standalone_corpus_is_refused() {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("guard-owner"), 0, 100).unwrap();

    assert_eq!(
        coord.register_corpus(&handle, standalone_corpus()),
        Err(GeniusLocusKitError::CorpusModeViolation {
            mode: CorpusOperatingMode::Standalone,
            index_unit: CorpusIndexUnitPolicy::WholeContent,
        }),
    );
    let request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    ).with_query_text("quasar");
    assert!(matches!(
        coord.recall_scored(&handle, request, NOW),
        Err(VerbDispatchError::RecallLaneUnavailable { lane: RecallLane::Corpus })
    ));
}

#[test]
fn refused_corpus_leaves_registered_corpus() {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("guard-owner"), 0, 100).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    coord.register_corpus(&handle, Arc::clone(&corpus)).expect("register attached");
    let frame = CaptureFrame::new(
        "quasar garden", CaptureChannel::Typed, "guard-room", LatticeAnchor::udc("000"),
        "guard-tests", "test-model-v1",
    );
    let drawer = coord.capture(&handle, frame, NOW).expect("capture");
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"));

    assert_eq!(
        coord.register_corpus(&handle, standalone_corpus()),
        Err(GeniusLocusKitError::CorpusModeViolation {
            mode: CorpusOperatingMode::Standalone,
            index_unit: CorpusIndexUnitPolicy::WholeContent,
        }),
    );
    let request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    ).with_query_text("quasar");
    let result = coord.recall_scored(&handle, request, NOW).expect("recall");
    assert!(result.hits.iter().any(|hit| hit.id == drawer.id));
}

#[test]
fn attached_whole_content_corpus_registers() {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("guard-owner"), 0, 100).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    coord.register_corpus(&handle, Arc::clone(&corpus)).expect("register attached");
    let frame = CaptureFrame::new(
        "quasar garden", CaptureChannel::Typed, "guard-room", LatticeAnchor::udc("000"),
        "guard-tests", "test-model-v1",
    );
    let drawer = coord.capture(&handle, frame, NOW).expect("capture");
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"));
    let request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    ).with_query_text("quasar");
    let result = coord.recall_scored(&handle, request, NOW).expect("recall");
    assert!(result.hits.iter().any(|hit| hit.id == drawer.id));
}

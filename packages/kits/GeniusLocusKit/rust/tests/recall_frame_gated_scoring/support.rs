// Shared setup for recall_frame_gated_scoring: the estate opener, the
// admissible and restricted capture frames, the attached corpus, and the
// default-frame recall request.

use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use locus_kit::drawer_operational::CaptureChannel;

use crate::attached_corpus::attached_corpus;

pub(super) const NOW: i64 = 1_700_000_001;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(super) fn open_one(owner_suffix: &str) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new(format!("owner-{owner_suffix}")), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Normal-sensitivity capture frame (default: .Normal).
pub(super) fn admissible_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "frame-gated-scoring",
        LatticeAnchor::udc("000"),
        "rd-01-tests",
        "test-model-v1",
    )
}

/// Restricted-sensitivity capture frame. The default recall frame applies
/// SensitivityAtMost(Elevated), so this drawer is excluded from all recall
/// results unless the caller explicitly widens the ceiling.
pub(super) fn restricted_frame(content: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "frame-gated-scoring",
        LatticeAnchor::udc("001"),
        "rd-01-tests",
        "test-model-v1",
    );
    f.sensitivity = AdjectiveSensitivity::Restricted;
    f
}

/// The estate's attached corpus (deterministic embedding).
pub(super) fn make_corpus(coord: &EstateCoordinator, h: &EstateHandle) -> Arc<CorpusContentEngine> {
    attached_corpus(coord, h, vec![EmbeddingModelConfig::Deterministic])
}

/// Indexes a captured drawer in `corpus` from its stored content.
pub(super) fn index_drawer(corpus: &CorpusContentEngine, drawer_id: &str, now: i64) {
    assert!(corpus.index_content(drawer_id, now).expect("index"), "captured drawer {drawer_id} must index");
}

/// Default-frame corpusOnly request (BitmapEvaluator injects SensitivityAtMost(Elevated)).
/// Uses Full hydration to exercise the content-sort tiebreak path (RD-01 §F2).
pub(super) fn default_request(query: &str, limit: usize) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    GLKRecallRequest::new(
        frame,
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        limit,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query)
}

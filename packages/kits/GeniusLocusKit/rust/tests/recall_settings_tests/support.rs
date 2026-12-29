//! Shared setup for the recall settings suites: the estate opener and the
//! union-best recall request.

use std::sync::Arc;

use corpus_kit::encoder::RerankDirective;
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_000;

/// Each drawer carries one of four query terms so every row is a lexical
/// match. Row and manifest tests need no content or corpus.
pub(super) fn open_estate(drawers: usize) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    if drawers == 0 {
        return (coord, h);
    }
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for i in 0..drawers {
        let term = ["ledger", "invoice", "clerk", "audit"][i % 4];
        let padding: Vec<String> = (0..=(i % 40)).map(|p| format!("w{i}x{p}")).collect();
        let content = format!("entry tag{i}zz {term} {}", padding.join(" "));
        let frame = CaptureFrame::new(
            &content, CaptureChannel::Typed, "recall-effort", LatticeAnchor::udc("0"), "recall-effort", "test-embed-v1",
        );
        let drawer = coord.capture(&h, frame, NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h)
}

pub(super) fn request(directive: Option<RerankDirective>) -> GLKRecallRequest {
    let mut frame = RecallFrame::new(vec![]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    let mut req = GLKRecallRequest::new(
        frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware, 20,
        RecallFallbackPolicy::FailClosed, RecallOrigin::Internal,
    ).with_query_text("ledger invoice clerk audit");
    if let Some(d) = directive {
        req = req.with_rerank_directive(d);
    }
    req
}

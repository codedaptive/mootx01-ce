// Shared setup for the late-hydration agreement suites: the estate opener,
// the capture frame, the recall request, the hit labels and the span-ledger
// and needle estates.

use std::collections::HashMap;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::{attached_corpus, register_attached};

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("late-hydration"), 0, 100).expect("open estate");
    (coord, h)
}

pub(super) fn frame(content: &str, room: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "late-hydration-tests", "test-model-v1")
}

pub(super) fn request(mode: GLKRecallMode, scoring: GLKRecallScoring, level: HydrationLevel, limit: usize, query: &str) -> GLKRecallRequest {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = level;
    GLKRecallRequest::new(f, mode, scoring, limit, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
        .with_query_text(query)
}

/// `(label, has a body)` per hit.
pub(super) fn labelled(result: &GLKRecallResult, ids: &[String]) -> Vec<(String, bool)> {
    let label: HashMap<&String, String> = ids.iter().enumerate().map(|(i, id)| (id, format!("d{i}"))).collect();
    result.hits.iter().map(|hit| (
        label.get(&hit.id).cloned().unwrap_or_else(|| "unlabelled".into()),
        hit.drawer.as_ref().is_some_and(|d| !d.content.is_empty()),
    )).collect()
}

pub(super) fn labels(result: &GLKRecallResult, ids: &[String]) -> Vec<String> {
    labelled(result, ids).into_iter().map(|(l, _)| l).collect()
}

pub(super) fn d(range: std::ops::RangeInclusive<usize>) -> Vec<String> {
    range.map(|i| format!("d{i}")).collect()
}

pub(super) fn span_ledger() -> (EstateCoordinator, EstateHandle, Vec<String>) {
    let (mut coord, h) = open();
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    let mut ids = Vec::new();
    for i in 0..200usize {
        let padding: Vec<String> = (0..(i % 9 + 1)).map(|p| format!("filler{}", p + i)).collect();
        let content = if i % 4 == 0 {
            format!("ledger note {i} {} reconciled by clerk {}", padding.join(" "), i % 13)
        } else {
            format!("invoice archive {i} {} filed by assistant {}", padding.join(" "), i % 11)
        };
        let drawer = coord.capture(&h, frame(&content, "span-stage-tests"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h, ids)
}

/// Only the oldest holds the query word. A count above the frontier (64)
/// puts it outside the locus lane's ranked head but inside the scan.
pub(super) fn needle_estate(count: usize) -> (EstateCoordinator, EstateHandle, Vec<String>) {
    let (mut coord, h) = open();
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    let mut ids = Vec::new();
    for i in 0..count {
        let content = if i == 0 { "needle in the oldest drawer".to_string() } else { format!("hay bale number {i}") };
        let drawer = coord.capture(&h, frame(&content, "needle-room"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    (coord, h, ids)
}

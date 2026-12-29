// Shared setup for the signal-exclusion parity tests: the two-drawer estate,
// the constant graph cache, the UnionBest + MatrixAware request and the shape
// and finals helpers.

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, GraphCache,
    RecallFallbackPolicy, RecallOrigin, RecallShape,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) struct ConstantGraphCache {
    pub(super) score: f32,
}
impl GraphCache for ConstantGraphCache {
    fn graph_score(&self, _drawer_id: &str) -> f32 {
        self.score
    }
}

fn cap_frame(content: &str, channel: CaptureChannel) -> CaptureFrame {
    CaptureFrame::new(
        content,
        channel,
        "signal-exclusion-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    )
}

pub(crate) fn two_drawer_estate() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    coord
        .capture(&h, cap_frame("signal exclusion alpha content", CaptureChannel::Typed), NOW)
        .expect("capture d1");
    coord
        .capture(&h, cap_frame("signal exclusion beta content", CaptureChannel::Voiced), NOW + 1)
        .expect("capture d2");
    (coord, h)
}

pub(super) fn matrix_req(shape: Option<RecallShape>) -> GLKRecallRequest {
    let mut req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    if let Some(s) = shape {
        req = req.with_recall_shape(s);
    }
    req
}

pub(super) fn shape(weights: &[(&str, f32)]) -> RecallShape {
    let mut m = HashMap::new();
    for (k, v) in weights {
        m.insert((*k).to_string(), *v);
    }
    RecallShape::new(m, None)
}

pub(super) fn finals(result: &GLKRecallResult) -> HashMap<String, f32> {
    result.hits.iter().map(|h| (h.id.clone(), h.score.final_score)).collect()
}

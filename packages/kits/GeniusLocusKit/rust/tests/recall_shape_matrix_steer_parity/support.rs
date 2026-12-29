// Shared setup for the recall_shape_matrix_steer_parity pieces: the constant
// graph and preference stores, the two-drawer estate, the seeded matrix tier
// and the request and shape builders.

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::matrix::{MatrixTier, MatrixValueCoord};
use genius_locus_kit::audit::UnifiedAuditValue;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring, GraphCache,
    PreferenceStore, RecallShape,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000;

/// Constant graph cache — every drawer gets the same score, so the column is
/// measured-uniform (normalize → 0.5 every slot) and its steered contribution
/// moves every fused final by the same deterministic amount. Mirrors Swift
/// `ConstantGraphCache` in RecallShapeMatrixSteerTests.
pub(super) struct ConstantGraphCache {
    pub(super) score: f32,
}
impl GraphCache for ConstantGraphCache {
    fn graph_score(&self, _drawer_id: &str) -> f32 {
        self.score
    }
}

/// Constant preference store — same constant-column rationale as the graph cache.
/// Mirrors Swift `ConstantPreferenceStore`.
pub(super) struct ConstantPreferenceStore {
    pub(super) score: f32,
}
impl PreferenceStore for ConstantPreferenceStore {
    fn preference_score(&self, _drawer_id: &str) -> f32 {
        self.score
    }
}

fn open_one() -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

fn cap_frame(content: &str, channel: CaptureChannel) -> CaptureFrame {
    CaptureFrame::new(
        content,
        channel,
        "matrix-steer-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    )
}

/// Open an estate with two drawers captured on distinct channels (so their
/// operational bitmaps differ and a temporal prior is seedable). Returns
/// (coord, handle, d1_id, d2_id).
pub(crate) fn two_drawer_estate() -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    String,
    String,
) {
    let (coord, h) = open_one();
    let d1 = coord
        .capture(&h, cap_frame("matrix steer alpha content", CaptureChannel::Typed), NOW)
        .expect("capture d1");
    let d2 = coord
        .capture(&h, cap_frame("matrix steer beta content", CaptureChannel::Voiced), NOW + 1)
        .expect("capture d2");
    (coord, h, d1.id, d2.id)
}

/// Rebuild a MatrixTier from the estate's audit log and seed a strong temporal
/// prior between the two drawers (mirrors Swift seedMatrixTier). Returns whether
/// the prior was actually seeded (distinguishable bitmaps).
pub(super) fn seed_matrix_tier(
    coord: &mut EstateCoordinator,
    h: &genius_locus_kit::handle::EstateHandle,
    d1: &str,
    d2: &str,
) -> bool {
    // Reads the audit log through `current_audit_log`, which returns the
    // freshly-replayed snapshot directly, so no separate feed step is needed.
    let log = coord.current_audit_log(h).expect("current_audit_log");
    let mut tier = MatrixTier::full_rebuild(&log, &std::collections::HashMap::new());
    let drawers = coord.all_drawers(h).unwrap_or_default();
    let d1_op = drawers.iter().find(|d| d.id == d1).map(|d| d.operational_bitmap as u64).unwrap_or(0);
    let d2_op = drawers.iter().find(|d| d.id == d2).map(|d| d.operational_bitmap as u64).unwrap_or(0);
    let mut seeded = false;
    if d1_op != 0 && d2_op != 0 && d1_op != d2_op {
        // locusSlice orders by eventTime DESC, so d2 (captured at NOW+1, later)
        // is first and becomes the recall query. Seed T[d2_op → d1_op] so
        // the scorer's T[(query=d2_op, candidate=d1_op, lag)] lookup finds
        // the prior and returns a non-zero temporal score.
        let src = MatrixValueCoord::new("operational", UnifiedAuditValue::Bitmap(d2_op));
        let tgt = MatrixValueCoord::new("operational", UnifiedAuditValue::Bitmap(d1_op));
        tier.apply_temporal_event(src, tgt, 2, 1000);
        seeded = true;
    }
    coord.register_matrix_tier(h, tier);
    seeded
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

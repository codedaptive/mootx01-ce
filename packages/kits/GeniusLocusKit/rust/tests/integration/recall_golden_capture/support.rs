// The recall golden's fixtures: each owning test file's builder, plus the
// graph-lane estate, each built with the sequential drawer-id seam.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};

/// One recall fixture: the estate, the question its tests ask, the limit
/// they ask it at, and whether it runs the full matrix or only its own
/// budget-stage request.
pub(super) struct GoldenFixture {
    pub(super) name: String,
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    pub(super) query: String,
    pub(super) limit: usize,
    pub(super) budget_only: bool,
}

impl GoldenFixture {
    fn new(name: &str, coord: EstateCoordinator, handle: EstateHandle, query: &str, limit: usize) -> Self {
        GoldenFixture { name: name.into(), coord, handle, query: query.into(), limit, budget_only: false }
    }
}

/// The estate `recall_graph_lane_tests::graph_expansion_candidate_carries_locus_graph`
/// builds inline: two drawers in two wings joined by one tunnel.
fn graph_lane_estate() -> (EstateCoordinator, EstateHandle) {
    const NOW: i64 = 1_700_000_100;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner-graph-lane-golden"), 0, 100).expect("open estate");
    let frame = |content: &str, room: &str| {
        CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "graph-lane-tests", "test-model-v1")
    };
    let a = coord.capture(&h, frame("locus-hit-A", "wing-A"), NOW).expect("capture A");
    let b = coord.capture(&h, frame("tunnel-neighbor-B", "wing-B"), NOW + 1).expect("capture B");
    let mut tunnel = TunnelCaptureFrame::new("wing-A", "wing-A", "wing-B", "wing-B", "graph-lane-link", "graph-lane-tests");
    tunnel.source_drawer_id = Some(a.id.clone());
    tunnel.target_drawer_id = Some(b.id.clone());
    coord.estate_for(&h).expect("estate").capture_tunnel(tunnel, NOW + 2).expect("capture tunnel");
    (coord, h)
}

/// Build one fixture with this thread's drawer ids restarted at the fixed
/// sequence, so every build of it carries the same ids.
fn fresh_ids<T>(build: impl FnOnce() -> T) -> T {
    locus_kit::drawer_id_mint::set_sequential_drawer_ids(true);
    build()
}

pub(super) fn fixtures() -> Vec<GoldenFixture> {
    use crate::*;
    let mut out = Vec::new();
    let plan_fixtures: [fn() -> recall_plan_equivalence::Fixture; 3] =
        [recall_plan_equivalence::four_drawer, recall_plan_equivalence::mmr, recall_plan_equivalence::cross_stage];
    for build in plan_fixtures {
        let f = fresh_ids(build);
        out.push(GoldenFixture::new(&format!("plan_equivalence/{}", f.name), f.coord, f.handle, &f.query, f.limit));
    }
    {
        let (c, h) = fresh_ids(|| union_best_mmr_parity::open_fixture_estate("owner-golden-mmr", &union_best_mmr_parity::BODIES));
        out.push(GoldenFixture::new("union_best_mmr/bodies", c, h, union_best_mmr_parity::QUERY, 2));
    }
    {
        let (c, h) = fresh_ids(|| union_best_budget_stages::open_estate(4, 4, |i| union_best_budget_stages::long_body(i, 80)));
        c.set_sub_span_window_budget_for_tests(2);
        let mut g = GoldenFixture::new("union_best_budget/sub_span", c, h, union_best_budget_stages::QUERY, 4);
        g.budget_only = true;
        out.push(g);
        let (c, h) = fresh_ids(|| union_best_budget_stages::open_estate(300, 0, |i| format!("{}item {i}", "ab ".repeat(1_400))));
        let mut g = GoldenFixture::new("union_best_budget/mmr", c, h, "", 300);
        g.budget_only = true;
        out.push(g);
    }
    {
        let (c, h, _, q, _) = fresh_ids(recall_hybrid_shape_parity::four_drawer_estate);
        out.push(GoldenFixture::new("hybrid_shape/four_drawer", c, h, &q, 4));
        let (c, h, _, q) = fresh_ids(recall_hybrid_raw_merge_parity::text_estate);
        out.push(GoldenFixture::new("hybrid_raw_merge/text", c, h, &q, 5));
        let (c, h, q) = fresh_ids(recall_union_best_raw_reporting_parity::text_estate);
        out.push(GoldenFixture::new("union_best_raw_reporting/text", c, h, &q, 5));
        let (c, h, q) = fresh_ids(recall_union_profile_seed_parity::text_estate);
        out.push(GoldenFixture::new("union_profile_seed/text", c, h, &q, 5));
        let (c, h, _) = fresh_ids(recall_shape_union_best_parity::two_provider_estate);
        out.push(GoldenFixture::new("shape_union_best/two_provider", c, h, recall_shape_union_best_parity::QUERY, 2));
        let (c, h, _) = fresh_ids(|| recall_shape_signed_weight_parity::estate_with_drawers(&recall_shape_signed_weight_parity::CONTENTS));
        out.push(GoldenFixture::new("shape_signed_weight/drawers", c, h, "apple mango banana fruit", 3));
        let (c, h, _, q) = fresh_ids(recall_shape_anti_similar_parity::large_estate);
        out.push(GoldenFixture::new("shape_anti_similar/large", c, h, &q, 10));
        let (c, h) = fresh_ids(recall_shape_signal_exclusion_parity::two_drawer_estate);
        out.push(GoldenFixture::new("shape_signal_exclusion/two_drawer", c, h, "alpha content", 2));
        let (c, h, _, _) = fresh_ids(recall_shape_matrix_steer_parity::two_drawer_estate);
        out.push(GoldenFixture::new("shape_matrix_steer/two_drawer", c, h, "matrix steer alpha", 2));
        let (c, h) = fresh_ids(recall_scored_parity::open_wired_estate);
        out.push(GoldenFixture::new("recall_scored/wired", c, h, "metamorphic rock formation", 5));
        let (c, h) = fresh_ids(span_rerank_stage_parity::open_estate);
        out.push(GoldenFixture::new("span_rerank_stage/ledger", c, h, "ledger reconciled clerk", 10));
        let (c, h) = fresh_ids(cross_encoder_stage_tests::open_estate);
        out.push(GoldenFixture::new("cross_encoder_stage/ledger", c, h, "ledger reconciled clerk", 10));
        let fixture = sub_span_scoring_switch::load_fixture();
        let mut bodies = fixture.ingested_bodies.clone();
        bodies.push(fixture.control_body.clone());
        let (c, h) = fresh_ids(|| sub_span_scoring_switch::open_estate(&bodies, fixture.ingested_bodies.len()));
        out.push(GoldenFixture::new("sub_span_scoring_switch/fixture", c, h, &fixture.query, fixture.limit));
        let (c, h) = fresh_ids(graph_lane_estate);
        out.push(GoldenFixture::new("graph_lane/two_wings", c, h, "locus-hit-A", 20));
    }
    locus_kit::drawer_id_mint::set_sequential_drawer_ids(false);
    out
}

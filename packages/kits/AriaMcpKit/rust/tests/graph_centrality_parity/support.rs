//! Shared harness for the graph-centrality producer tests: the pinned clock,
//! drawer capture, the star builder, and the cache the producer would register.

use aria_mcp::estate_registry::EstateRegistry;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use neuron_kit::graph_centrality::{
    build_centrality_graph, compute_centrality_scores, GraphCentralityCache,
};

// Epoch milliseconds: the Drawer capture, tunnel, KG fact and recall clock.
pub(super) const NOW: i64 = 1_700_000_000_000;

// ── Harness ────────────────────────────────────────────────────────────────────

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "centrality",
        LatticeAnchor::udc("0"),
        "centrality-tests",
        "test-embed-v1",
    )
}

/// Capture a drawer through the coordinator and return its generated id.
pub(super) fn capture(registry: &EstateRegistry, content: &str) -> String {
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, cap_frame(content), NOW)
        .expect("capture")
        .id
}

/// Create a drawer-to-drawer tunnel between two REAL captured drawer ids. The
/// producer filters edges to live drawers, so endpoints must be real ids.
fn add_tunnel(registry: &EstateRegistry, src: &str, tgt: &str) {
    let mut frame =
        TunnelCaptureFrame::new("centrality", "r", "centrality", "r", "relates", "centrality-tests");
    frame.source_drawer_id = Some(src.to_string());
    frame.target_drawer_id = Some(tgt.to_string());
    let coord = registry.coord.lock().unwrap();
    let estate = coord.estate_for(&registry.default.handle).expect("estate");
    estate.capture_tunnel(frame, NOW).expect("capture_tunnel");
}

/// Build a star: one hub tunnelled to N spokes. Returns (hub_id, spoke_ids).
pub(super) fn build_star(registry: &EstateRegistry, spoke_count: usize) -> (String, Vec<String>) {
    let hub = capture(registry, "hub memory");
    let mut spokes = Vec::new();
    for i in 0..spoke_count {
        let s = capture(registry, &format!("spoke {i}"));
        add_tunnel(registry, &hub, &s);
        spokes.push(s);
    }
    (hub, spokes)
}

/// The cache the producer WOULD register, built from the same reads + adjacency
/// + oracle the duty uses. Used by the pure proofs.
pub(super) fn produced_cache(registry: &EstateRegistry) -> (GraphCentralityCache, Vec<String>) {
    let coord = registry.coord.lock().unwrap();
    let h = &registry.default.handle;
    // Hint drawers (AI_Charter_Hint room) are normal drawers — included in the
    // centrality graph like any other drawer. No exclusion filter.
    let drawers: Vec<_> = coord
        .all_drawers(h)
        .expect("all_drawers")
        .into_iter()
        .collect();
    let tunnels = coord.all_tunnels(h).expect("all_tunnels");
    let facts = coord.recall_kg_facts(h).expect("recall_kg_facts");
    let graph = build_centrality_graph(&drawers, &tunnels, &facts);
    let node_ids = graph.node_ids.clone();
    let scores = compute_centrality_scores(&graph, "parity-test-estate", 0.0);
    (GraphCentralityCache::new(scores), node_ids)
}

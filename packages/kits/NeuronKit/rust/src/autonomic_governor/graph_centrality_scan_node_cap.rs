// autonomic_governor/graph_centrality_scan_node_cap.rs
//
// The `GRAPH_CENTRALITY_SCAN_NODE_CAP` constant.

// ── Per-tick work caps ────────────────────────────────────────────────────

/// Maximum number of live drawers scored per graph-centrality scan.
///
/// Bounds the per-tick O(n²) edge build on large estates.
/// Drawers beyond the cap score 0.0 (spec C-16 — identical to
/// "no cache registered"). Applied to live (non-tombstoned) drawers sorted
/// ascending by id before building the centrality graph, so the capped subset
/// is stable and deterministic.
pub const GRAPH_CENTRALITY_SCAN_NODE_CAP: usize = 10_000;

// viz_graph_signals.rs
//
// Canonical metric names for the Topology VizGraph telemetry layer.
//
// Metric names, tag semantics, and the call contract are a cross-port
// contract; any change must land in both legs.
//
// Signal semantics:
//   community.assignment  — Louvain partition complete
//   centrality.score      — power-iteration complete
//   nmf.factor            — NMF factorisation complete
//   anomaly.flag          — rolling z-score complete
//   edge.decayed_weight   — matrix decay pass complete
//
// Caller contract:
//   - Pass `estate` and `ts` from the call site.
//   - Never read a clock inside substrate-ml. The `ts` argument is
//     forwarded directly to report!().
//

/// Canonical metric names for the VizGraph telemetry layer.
///
/// Each constant is a `&'static str` used as the `name` field of
/// `StatSample::Metric`. Using a single authoritative module prevents
/// typos from producing orphaned metrics.
///
/// The module is named `VizGraphSignals` so call sites read
/// `VizGraphSignals::COMMUNITY_ASSIGNMENT`. The snake_case lint is suppressed on purpose.
#[allow(non_snake_case)]
pub mod VizGraphSignals {
    /// Emitted when `CommunityDetection::detect` completes.
    /// Value = number of communities found. Tags: estate, node_count, community_count.
    pub const COMMUNITY_ASSIGNMENT: &str = "community.assignment";

    /// Emitted when `EigenvalueCentrality::compute` completes.
    /// Value = 1.0 (completion indicator). Tags: estate, node_count, iterations_to_convergence.
    pub const CENTRALITY_SCORE: &str = "centrality.score";

    /// Emitted when `NMFAlternatingLeastSquares::factorize` completes.
    /// Value = final reconstruction error. Tags: estate, rows, cols, rank.
    pub const NMF_FACTOR: &str = "nmf.factor";

    /// Emitted when `AnomalyDetection::rolling_z_score` or
    /// `rolling_modified_z_score` completes.
    /// Value = abs(z-score). Tags: estate, method, window_size.
    pub const ANOMALY_FLAG: &str = "anomaly.flag";

    /// Emitted when `decay::apply` completes.
    /// Value = applied decay factor. Tags: estate, matrix_rows, matrix_cols, elapsed_seconds.
    pub const EDGE_DECAYED_WEIGHT: &str = "edge.decayed_weight";
}

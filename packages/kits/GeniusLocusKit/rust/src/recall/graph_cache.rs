// GraphCache: the per-estate graph-projection cache the director reads.

/// Cache of pre-built graph projections for one estate.
///
/// Implementations hold pre-computed per-drawer graph centrality scores
/// (e.g. random-walk stationary distributions, eigenvalue centrality) built
/// during the dreaming cycle. The director queries this cache for candidate-
/// frontier lookups only — no synchronous estate-wide analytics are performed at
/// recall time (spec §15).
///
/// When no implementation is registered for an estate the graph column remains
/// 0.0, which is correct and not an error.
pub trait GraphCache: Send + Sync {
    /// Return the graph centrality score for the given drawer ID.
    ///
    /// Returns 0.0 when the drawer is not in the cache. Must not perform any
    /// synchronous estate-wide graph traversal.
    fn graph_score(&self, drawer_id: &str) -> f32;
}

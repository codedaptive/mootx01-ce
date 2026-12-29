// brain/signals/vector_similarity/association_edge_checker.rs — the optional
// pre-emission check for an existing association edge.

use std::sync::Arc;

/// Optional pre-emission check: returns `true` if an active association
/// edge already exists between the two drawer IDs (either direction).
/// When `Some`, pairs that return `true` are suppressed before frames are
/// emitted — prevents VectorSimilaritySignal from churning redundant
/// `Associate` frames every 300 seconds on an unchanged neighbourhood.
/// Fail-open: returning `false` (e.g. on error) is safe because the
/// DB-level uniqueness constraint (LocusKit v10) still blocks duplicate
/// persistence.
pub type AssociationEdgeChecker = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;

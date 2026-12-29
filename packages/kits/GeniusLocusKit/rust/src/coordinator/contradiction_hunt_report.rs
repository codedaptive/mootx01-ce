//! `ContradictionHuntReport`.

use super::*;

/// One hunt pass's outcome. `vector_store_available == false` means the
/// estate has no registered VectorStore — the pass is a no-op, reported
/// honestly rather than as a silent zero.

#[derive(Debug, Clone)]
pub struct ContradictionHuntReport {
    pub vector_store_available: bool,
    pub probes_scanned: usize,
    pub pairs_screened: usize,
    pub proposed: Vec<ProposedContradiction>,
    pub borderline: Vec<BorderlineContradiction>,
    /// Pairs skipped because a `contradicts` tunnel already exists between
    /// them (any lifecycle — includes rejected reviews).
    pub deduplicated: usize,
}

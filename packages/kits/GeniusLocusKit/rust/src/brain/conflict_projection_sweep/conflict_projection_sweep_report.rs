// `ConflictProjectionSweepReport`: one sweep's outcome.

use super::{ConflictFinding, ConflictSweepCounts};
use crate::brain::conflict_projection_pass::ConflictProjectionDiagnostics;

/// One sweep's outcome. Deterministic for a given estate state.
#[derive(Debug, Clone)]
pub struct ConflictProjectionSweepReport {
    /// Projection exclusion counts (`coverage: projected/scanned`).
    pub diagnostics: ConflictProjectionDiagnostics,
    /// Coordinate buckets that hit the cap (report line only when > 0).
    pub truncated_buckets: usize,
    /// Within-bucket pairs evaluated this sweep.
    pub pairs_evaluated: usize,
    pub counts: ConflictSweepCounts,
    /// Full detail for ProvenContradiction findings — the block the report
    /// renders (result id, rule, coordinate, reasons, source ids).
    pub proven: Vec<ConflictFinding>,
    /// Full detail for HistoricalSuccession findings — the "superseded,
    /// not conflicting" ledger.
    pub historical: Vec<ConflictFinding>,
}

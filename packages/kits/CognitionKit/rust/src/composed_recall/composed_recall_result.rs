//! The composed recall's result.

use genius_locus_kit::composed_recall_operators::{ComposedUnitBody, ScoreSignal};

use super::ComposedRecallTrace;

/// The composed recall's result: the picked units in pick order, each with
/// its members' ids and times, every score column read, its `replaced_by`
/// and its bodies within the budget (`ComposedUnitBody`); the count of
/// member rows the sensitivity ceiling withheld; the requested signals whose
/// column could not be read (no corpus, no span encoder), in request order;
/// and the per-stage counts.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedRecallResult {
    /// The picked units with their bodies.
    pub units: Vec<ComposedUnitBody>,
    /// Member rows withheld by the default sensitivity ceiling at hydration.
    pub withheld: usize,
    /// Requested signals whose source is not registered: their column is
    /// absent from every unit.
    pub absent_signals: Vec<ScoreSignal>,
    /// Per-stage counts.
    pub trace: ComposedRecallTrace,
}

// `TieredContradictionReport`: one tiered search's outcome.

use super::{TierFinding, TierLaneCounts, TieredSearchDiagnostics, TieredSearchMode};

/// One tiered search's outcome. Deterministic for a given estate
/// state: every section is sorted on an explicit key, so retrieval
/// iteration order cannot leak into the report. Sections are ALWAYS in
/// tier order 1, 2, 3 and never interleaved — tiers are epistemic
/// classes, and the report shape enforces that a strong tier-3 cannot
/// outrank a weak tier-1.
#[derive(Debug, Clone, PartialEq)]
pub struct TieredContradictionReport {
    pub mode: TieredSearchMode,
    pub tier1: Vec<TierFinding>,
    pub tier2: Vec<TierFinding>,
    pub tier3: Vec<TierFinding>,
    pub tier1_counts: TierLaneCounts,
    pub tier2_counts: TierLaneCounts,
    pub tier3_counts: TierLaneCounts,
    pub diagnostics: TieredSearchDiagnostics,
}

impl TieredContradictionReport {
    pub fn empty(mode: TieredSearchMode) -> Self {
        Self {
            mode,
            tier1: Vec::new(),
            tier2: Vec::new(),
            tier3: Vec::new(),
            tier1_counts: TierLaneCounts::default(),
            tier2_counts: TierLaneCounts::default(),
            tier3_counts: TierLaneCounts::default(),
            diagnostics: TieredSearchDiagnostics::empty(),
        }
    }
}

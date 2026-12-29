// `TieredSearchDiagnostics`: truncation and availability diagnostics of a
// tiered search.

/// Truncation and availability diagnostics — every place a bounded
/// pass may have dropped candidates is visible here, never silent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TieredSearchDiagnostics {
    /// False when a lexical lane ran and the estate has no registered
    /// VectorStore (the lexical lanes are honest no-ops, matching the
    /// hunter's reporting). A tier-1-only run reports true — the typed
    /// lane needs no vector store.
    pub vector_store_available: bool,
    /// Probe ids scanned by the shared lexical retrieval pass (0 when
    /// no lexical lane ran).
    pub probes_scanned: usize,
    /// The typed sweep's coordinate buckets that hit the bucket cap
    /// (0 when tier 1 did not run).
    pub sweep_truncated_buckets: usize,
    /// Qualifying candidates seen per lane BEFORE the fetch cap —
    /// candidates > fetched means the cap truncated that lane.
    pub tier1_candidates: usize,
    pub tier2_candidates: usize,
    pub tier3_candidates: usize,
    /// Tier-1 proven findings excluded by the search's sensitivity
    /// posture (ceiling above Elevated). Counted apart so the gate's
    /// activity is visible in the report — the same reason the typed
    /// proposal loop counts `ceiling_skipped` separately.
    pub tier1_ceiling_filtered: usize,
}

impl TieredSearchDiagnostics {
    pub fn empty() -> Self {
        Self {
            vector_store_available: true,
            ..Self::default()
        }
    }
}

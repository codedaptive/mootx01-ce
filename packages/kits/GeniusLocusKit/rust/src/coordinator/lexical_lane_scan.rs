//! `LexicalLaneScan`: One lexical retrieval pass's classified output — the tier-2/3 half of the
//! tiered search, factored so `tiered_contradiction_search` (the read verb) and
//! `propose_conflict_tunnels` (the P2.5 filing pass) consume the IDENTICAL retrieval + cue screen.

/// One lexical retrieval pass's classified output — the tier-2/3 half
/// of the tiered search, factored so `tiered_contradiction_search` (the
/// read verb) and `propose_conflict_tunnels` (the P2.5 filing pass)
/// consume the IDENTICAL retrieval + cue screen. `tier2_ranked` /
/// `tier3_ranked` are ranked (`rank_lexical`) and UNCAPPED — each
/// consumer applies its own fetch budget.
pub(super) struct LexicalLaneScan {
    pub(super) vector_store_available: bool,
    pub(super) probes_scanned: usize,
    /// Qualifying candidates seen per lane BEFORE any cap.
    pub(super) tier2_candidates: usize,
    pub(super) tier3_candidates: usize,
    pub(super) tier2_ranked: Vec<crate::brain::tiered_contradiction_search::TierFinding>,
    pub(super) tier3_ranked: Vec<crate::brain::tiered_contradiction_search::TierFinding>,
}

impl LexicalLaneScan {
    pub(super) fn empty() -> Self {
        LexicalLaneScan {
            vector_store_available: true,
            probes_scanned: 0,
            tier2_candidates: 0,
            tier3_candidates: 0,
            tier2_ranked: Vec::new(),
            tier3_ranked: Vec::new(),
        }
    }
}

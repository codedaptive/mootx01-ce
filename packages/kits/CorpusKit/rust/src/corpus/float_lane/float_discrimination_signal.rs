/// Per-query discrimination signal from the dense float lane.
///
/// Measures how spread the top-K
/// cosine similarity scores are, distinguishing a contrastive regime (clear
/// semantic winner) from a saturated regime (all scores near-uniform, as
/// observed with short chat turns dominated by stopword mass —
/// pairwise document cosines 0.93–0.98 collapse query-to-document cosines
/// to a similarly narrow band).
///
/// **Statistic:** `relative_spread = (max_sim − min_sim) / max(max_sim, 0.001)`
/// - Saturated: spread ≈ 0.05 (no clear winner).
/// - Contrastive: spread ≥ 0.15.
/// - O(1) from the already-sorted `.Hits` list (first and last elements).
/// - Degrades safely when `max_sim ≤ 0`: returns 0.0 (treat as saturated).
///
/// **Design boundary:** CorpusKit measures; GLK (coordinator) applies policy.
/// No behaviour change inside CorpusKit — measurement only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatDiscriminationSignal {
    /// Relative spread of top-K hit cosines: (max − min) / max (or 0 when max ≤ 0).
    ///
    /// 0.0 = perfectly saturated; 1.0 = maximally discriminating.
    ///
    /// Threshold guidance for GLK consumers (advisory; CorpusKit applies none):
    ///   < 0.10 → clearly saturated — strong discount.
    ///   0.10–0.15 → transition band — partial discount.
    ///   ≥ 0.15 → contrastive — no discount (discrimination_factor = 1.0).
    pub relative_spread: f32,
    /// Hit count K used to compute the spread (top-K hits, after limit truncation).
    pub hit_count: usize,
}

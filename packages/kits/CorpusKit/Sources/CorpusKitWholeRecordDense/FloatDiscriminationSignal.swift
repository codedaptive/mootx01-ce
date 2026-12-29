// FloatDiscriminationSignal.swift
//
// The discrimination signal of the whole-record dense float lane.

import Foundation

/// Per-query discrimination signal from the dense float lane.
///
/// Measures how spread the top-K cosine similarity scores are, distinguishing
/// a contrastive regime (clear semantic winner) from a saturated regime (all
/// scores near-uniform, as observed with short chat turns dominated by stopword
/// mass — pairwise document cosines 0.93–0.98 collapse query-to-document cosines
/// to a similarly narrow band).
///
/// **Statistic choice — relative spread:**
/// `relativeSpread = (maxSim − minSim) / max(maxSim, 0.001)`
/// - Saturated regime (short-text RI vectors): spread ≈ 0.05 (no clear winner).
/// - Contrastive regime (meaningful semantic hit): spread ≥ 0.15.
/// - Only two values needed: the first and last of the already-sorted `.hits`
///   list — O(1) cost with zero extra store access or embed calls.
/// - Degrades safely when `maxSim ≤ 0`: returns 0.0 (treat as saturated).
///
/// **Design boundary:** CorpusKit computes and reports; GLK (RecallDirector)
/// decides what to do with the signal. CorpusKit never changes behaviour based
/// on it — measurement only. Standalone CorpusKit consumers receive the raw
/// signal for their own fusion decisions.
public struct FloatDiscriminationSignal: Sendable {
    /// Relative spread of top-K hit cosines: (max − min) / max (or 0 when max ≤ 0).
    ///
    /// 0.0 = perfectly saturated (all scores identical, or max cosine non-positive);
    /// 1.0 = maximally discriminating (best score, worst near 0).
    ///
    /// Threshold guidance for GLK consumers (defined in RecallDirector):
    ///   < 0.10 → clearly saturated regime — strong discount.
    ///   0.10–0.15 → transition band — partial discount.
    ///   ≥ 0.15 → contrastive — no discount (discriminationFactor = 1.0).
    public let relativeSpread: Float

    /// Hit count K used to compute the spread (top-K hits, after limit truncation).
    public let hitCount: Int
}

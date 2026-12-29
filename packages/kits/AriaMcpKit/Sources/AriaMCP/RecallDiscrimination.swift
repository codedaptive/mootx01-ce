// RecallDiscrimination.swift
//
// A pure, scale-independent helper that classifies how well a ranked recall
// result distinguishes its top hit from the rest of the list.
//
// This is a CONFIDENCE HEURISTIC, not a ranking signal. It is computed from
// the scores the recall tools ALREADY have and is appended to the tool result
// so the calling AI can interpret low-discrimination results correctly (treat
// as effectively unranked, prefer lexical modes) rather than acting on noise.
//
// The metric is intentionally lightweight: one relative gap ratio from rank-1
// to rank-2, and a spread ratio from rank-1 to the last result. Both are
// relative (divided by max(|s0|, EPS)) so the classification is
// score-scale-agnostic — it applies whether scores are in [0, 1] or [0, 1000].
//
// ## Dense-lane dark cap (saturation discount)
//
// When no span rerank stage is registered for the estate, the ranking is
// lexical/BM25 only: the span stage is the one dense provider in the product.
// With a registered stage the encoder reorders the
// lexical head, so the ranking carries a semantic signal and the cap does
// NOT fire.
//
// A pure-lexical ranking CAN produce a high score-gap (e.g. one memory
// contains the exact query token, others do not), but the relative-gap
// classification alone overstates the signal when no semantic component
// contributed: the saturation discount is missing. When no span rerank stage
// is registered, the result is capped at .medium
// and a caveat is appended to the result line so the calling AI knows the
// ranking is lexical-only.
//
// The cap condition is computed by `denseLaneDark(spanRerankRegistered:)`
// and applied by `resultLine(for:denseLaneDark:)`. The plain `resultLine(for:)`
// overload (no dark-lane parameter) serves callers that have no dense-lane
// context (e.g. `recall_shaped`).

import Foundation

/// Compute the discrimination level for an ordered score list.
///
/// - Parameter scores: Scores in descending order (highest first). The list
///   must already be sorted; this function does NOT sort.
///
/// Thresholds (heuristic defaults — tune with a real estate; do NOT rank with
/// these values):
///   - `LOW_MARGIN`  = 0.05 — relative gap between rank-1 and rank-2 at which
///     the top result is indistinguishable from rank-2.
///   - `LOW_SPREAD`  = 0.15 — relative gap between rank-1 and the last result
///     at which the entire list is effectively flat.
///   - `HIGH_MARGIN` = 0.25 — relative gap at which rank-1 is clearly the
///     best match.
///   - `EPS`         = 1e-9 — prevents division by zero on all-zero score lists.
public enum RecallDiscrimination {

    // MARK: - Threshold constants

    /// Minimum relative gap (rank-1 vs rank-2) for a "not low" classification.
    static let LOW_MARGIN: Double = 0.05
    /// Minimum relative spread (rank-1 vs last) for a "not low" classification.
    static let LOW_SPREAD: Double = 0.15
    /// Minimum relative gap (rank-1 vs rank-2) for a "high" classification.
    static let HIGH_MARGIN: Double = 0.25
    /// Epsilon prevents division by zero on all-zero score vectors.
    static let EPS: Double = 1e-9

    // MARK: - Public API

    /// Classify the discrimination level of an ordered score list.
    public static func classify(_ scores: [Double]) -> DiscriminationLevel {
        guard scores.count >= 2 else { return .single }

        let s0 = scores[0]
        let s1 = scores[1]
        let sLast = scores[scores.count - 1]

        // Denominator: magnitude of the top score, floored at EPS so a
        // zero-top-score list still produces well-defined ratios (all ratios
        // become 0 / EPS ≈ 0 → "low").
        let denom = max(abs(s0), EPS)
        let topGap = (s0 - s1) / denom
        let spread = (s0 - sLast) / denom

        if topGap >= HIGH_MARGIN {
            return .high
        }
        if topGap < LOW_MARGIN && spread < LOW_SPREAD {
            return .low
        }
        return .medium
    }

    // MARK: - Dense-lane dark predicate

    /// Whether this ranking is lexical-only for the purposes of the
    /// discrimination cap: the estate has no span rerank stage registered
    /// (`GeniusLocusKit.isSpanRerankRegistered(for:)`). The span stage is the
    /// one dense provider in the product, so its absence
    /// is the whole predicate; with a stage registered the encoder reorders
    /// the lexical head and the ranking carries a semantic signal.
    public static func denseLaneDark(spanRerankRegistered: Bool) -> Bool {
        !spanRerankRegistered
    }
}

import Foundation

extension RecallDiscrimination {
    // MARK: - Result line

    /// The AI-facing discrimination line to append to a ranked recall result.
    ///
    /// The wording is intentionally factual and action-oriented so the calling
    /// AI knows what to do, not just what the level is.
    ///
    /// When `denseLaneDark` is `true` (no span rerank stage is registered, per
    /// `denseLaneDark(spanRerankRegistered:)`), a `.high` level is capped to
    /// `.medium` and a caveat is appended so the calling AI knows the ranking
    /// is lexical-only.
    public static func resultLine(
        for level: DiscriminationLevel,
        denseLaneDark: Bool = false
    ) -> String {
        // Apply the dense-lane-dark cap: "high — clear top result" is
        // misleading when the semantic lane was unavailable. Cap to medium and
        // append a caveat so the calling AI prefers moot_recall_precise.
        let effectiveLevel: DiscriminationLevel
        if denseLaneDark && level == .high {
            effectiveLevel = .medium
        } else {
            effectiveLevel = level
        }

        let base: String
        switch effectiveLevel {
        case .single:
            base = "discrimination: n/a — single/zero results."
        case .high:
            // Only reachable when denseLaneDark == false (saturation discount not applied).
            base = "discrimination: high — clear top result."
        case .medium:
            base = "discrimination: medium — partial separation."
        case .low:
            // For small estates the semantic/associative modes (conceptual
            // shaped-recall, partial_cue) produce narrower relative score gaps —
            // low discrimination is expected here, not an error.
            // Direct the AI toward lexical/precise modes for precision retrieval.
            base = "discrimination: low — top results are within epsilon; treat as effectively unranked. "
                + "Prefer moot_recall_precise / moot_memory_search (ordering: byRelevanceDesc) for "
                + "precision, or widen the query."
        case .notFound:
            // The query carried distinctive tokens (numbers or capitalised words)
            // that are reliable identity markers — yet zero candidates matched
            // any of them. Returning a ranked list here would be fabrication.
            // Direct the AI to try a different query or confirm the content exists.
            base = "discrimination: not_found — query contains distinctive tokens but no stored memory "
                + "matches them. The content may not exist in this estate. "
                + "Try moot_memory_search to confirm, or rephrase the query."
        }

        // Append the dense-lane-dark caveat when the cap fired. The caveat is
        // added regardless of the uncapped level (high -> medium cap) so the AI
        // always knows WHY the signal is capped.
        if denseLaneDark && level == .high {
            return base + " (semantic lane dark — ranking is lexical-only; prefer moot_recall_precise.)"
        }
        return base
    }
}

// ConflictCue+Evaluate.swift
//
// The pairwise screen of `ConflictCue` (ConflictCue.swift).

import Foundation

extension ConflictCue {
    /// Evaluate the conflict screen over two content strings. Returns the
    /// strongest cue found (checked valueDivergence → negationAsymmetry →
    /// markerRevision) with its score, or `.none` with score 0.
    public static func evaluate(_ a: String, _ b: String) -> ConflictCueResult {
        let tokensA = tokenize(a)
        let tokensB = tokenize(b)
        guard !tokensA.isEmpty, !tokensB.isEmpty else {
            return ConflictCueResult(kind: .none, score: 0)
        }
        // Identical claims are agreement, not conflict.
        guard tokensA != tokensB else {
            return ConflictCueResult(kind: .none, score: 0)
        }

        // ── Cue 1: value divergence ────────────────────────────────────
        // Same-length streams of ≥ 4 tokens whose differing positions ALL
        // carry a digit. Score: fraction of shared template, so a single
        // changed value in a long sentence scores near 1.
        if tokensA.count == tokensB.count, tokensA.count >= 4 {
            var diffs = 0
            var allDiffsAreValues = true
            for (ta, tb) in zip(tokensA, tokensB) where ta != tb {
                diffs += 1
                let bothCarryDigit =
                    ta.contains(where: { $0.isNumber }) && tb.contains(where: { $0.isNumber })
                if !bothCarryDigit { allDiffsAreValues = false }
            }
            if diffs > 0, allDiffsAreValues {
                let score = Float(tokensA.count - diffs) / Float(tokensA.count)
                return ConflictCueResult(kind: .valueDivergence, score: score)
            }
        }

        // Underlying-claim similarity with negation cues stripped, so the
        // negation itself does not depress the overlap it is evidence for.
        let strippedA = stripNegation(tokensA).joined(separator: " ")
        let strippedB = stripNegation(tokensB).joined(separator: " ")
        let claimSimilarity = ShingleSimilarity.similarity(strippedA, strippedB)

        // ── Cue 2: negation asymmetry ──────────────────────────────────
        let negatedA = negationCount(tokensA) > 0
        let negatedB = negationCount(tokensB) > 0
        if negatedA != negatedB, claimSimilarity >= borderlineThreshold {
            return ConflictCueResult(kind: .negationAsymmetry, score: claimSimilarity)
        }

        // ── Cue 3: revision marker ─────────────────────────────────────
        let markerA = hasMarker(tokensA)
        let markerB = hasMarker(tokensB)
        if markerA != markerB, claimSimilarity >= borderlineThreshold {
            return ConflictCueResult(kind: .markerRevision, score: claimSimilarity)
        }

        // ── Cue 4: word exclusion ──────────────────────────────────────
        // The weakest cue runs only when cues 1-3 all decline, so it never
        // changes a result they return. Targets word-valued mutual exclusions over
        // the same subject: "Riley Nakamura works at Acme Robotics" vs
        // "Riley Nakamura works at Northwind Analytics".
        //
        // Guards, in order:
        //   - negation or marker ASYMMETRY → cues 2/3 own that pair
        //     shape; if they declined (claim similarity below the
        //     borderline bar) the pair stays none rather than
        //     downgrading into this weaker cue.
        //   - digit-bearing tails on BOTH sides → value territory:
        //     digit-vs-digit diffs belong to valueDivergence, and the
        //     pure-digit "sarah chen 3" vs "sarah chen 7" shape is a
        //     cross-ENTITY difference (different subjects), the known
        //     false-positive class this guard exists to exclude.
        //   - the shared anchor must be substantial (minimum leading-run
        //     length AND minimum fraction of the longer stream) so
        //     unrelated sentences score none.
        if negatedA == negatedB, markerA == markerB {
            // Shared leading token run — the subject/predicate anchor.
            var anchor = 0
            while anchor < tokensA.count, anchor < tokensB.count,
                  tokensA[anchor] == tokensB[anchor] {
                anchor += 1
            }
            let tailA = tokensA[anchor...]
            let tailB = tokensB[anchor...]
            // Both value phrases must exist: a pure prefix/extension pair
            // ("… in Paris" vs "… in Paris anymore") is not an exclusion.
            if anchor >= wordExclusionMinAnchorTokens, !tailA.isEmpty, !tailB.isEmpty {
                let tailACarriesDigit = tailA.contains { $0.contains(where: { $0.isNumber }) }
                let tailBCarriesDigit = tailB.contains { $0.contains(where: { $0.isNumber }) }
                if !(tailACarriesDigit && tailBCarriesDigit) {
                    // Anchor overlap vs divergence: the fraction of the
                    // LONGER stream covered by the shared anchor, so a
                    // long unmatched tail on either side dilutes it.
                    let total = max(tokensA.count, tokensB.count)
                    let anchorFraction = Float(anchor) / Float(total)
                    if anchorFraction >= wordExclusionMinAnchorFraction {
                        // Map the anchor fraction into the borderline band
                        // and clamp: the score can NEVER reach
                        // strongThreshold, so this cue only ever surfaces
                        // candidates for the BYOAI client — "maybe?" is
                        // enforced structurally, not by tuning.
                        let raw = borderlineThreshold + wordExclusionBandWidth * anchorFraction
                        let score = min(raw, wordExclusionCeiling)
                        return ConflictCueResult(kind: .wordExclusion, score: score)
                    }
                }
            }
        }

        return ConflictCueResult(kind: .none, score: 0)
    }
}

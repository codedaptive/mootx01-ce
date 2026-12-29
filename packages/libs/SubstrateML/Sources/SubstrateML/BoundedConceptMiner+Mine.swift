// BoundedConceptMiner+Mine.swift
//
// The bounded mining pass of `BoundedConceptMiner` (BoundedConceptMiner.swift).

import Foundation
import SubstrateTypes

extension BoundedConceptMiner {
    /// Mines bounded concepts from `context`. Returns concepts sorted
    /// by support descending, then intent size ascending, then
    /// lexicographic intent (the stable key), truncated to
    /// `maxConcepts`.
    ///
    /// In `.single` mode (default): seeds from frequent single
    /// attributes only.
    ///
    /// In `.multi` mode: additionally seeds from frequent 2-attribute
    /// pairs. Each pair whose extent ≥ `minSupport` generates one
    /// closure (deduped by intent). The number of pairs tried is
    /// capped by `maxSeeds`.
    public func mine(context: FormalContext) -> [FormalConcept] {
        guard maxConcepts > 0, maxIntentSize > 0, context.rowCount > 0 else {
            return []
        }
        let support = Swift.max(1, minSupport)

        // Single-attribute seed pass: one closure per frequent
        // attribute, deduplicated by intent. Sorted-attribute
        // iteration order makes the dedup map deterministic.
        var byIntent: [[FormalAttribute]: FormalConcept] = [:]
        var frequentAttrIndices: [Int] = []

        for a in 0..<context.attributes.count {
            let rows = context.rowsBits(ofAttributeAt: a)
            if rows.popcount < support { continue }
            frequentAttrIndices.append(a)

            // closure([seed]) — single-attribute extent; the closure
            // is one intent-derivation over that row bitset.
            let intent = context.intentAttributes(ofRowBits: rows)
            if intent.count > maxIntentSize { continue }
            if byIntent[intent] != nil { continue }

            byIntent[intent] = FormalConcept(
                extent: rows.setBits.map { FormalContext.RowID($0) },
                intent: intent,
                support: rows.popcount,
                stability: nil
            )
        }

        // Multi-attribute seed pass (only in .multi mode): seed from
        // frequent 2-attribute pairs of the frequent single attributes.
        // Pairs are visited in sorted-attribute index order (i < j),
        // which is deterministic. The number of pairs tried is capped
        // by maxSeeds to bound combinatorial cost.
        if seedMode == .multi {
            var pairsTried = 0
            outerLoop: for i in 0..<frequentAttrIndices.count {
                for j in (i + 1)..<frequentAttrIndices.count {
                    guard pairsTried < maxSeeds else { break outerLoop }
                    pairsTried += 1

                    let ai = frequentAttrIndices[i]
                    let aj = frequentAttrIndices[j]

                    // Extent of the pair = intersection of each
                    // attribute's row bitset.
                    var pairRows = context.rowsBits(ofAttributeAt: ai)
                    pairRows.formIntersection(context.rowsBits(ofAttributeAt: aj))
                    if pairRows.popcount < support { continue }

                    let intent = context.intentAttributes(ofRowBits: pairRows)
                    if intent.count > maxIntentSize { continue }
                    if byIntent[intent] != nil { continue }

                    byIntent[intent] = FormalConcept(
                        extent: pairRows.setBits.map { FormalContext.RowID($0) },
                        intent: intent,
                        support: pairRows.popcount,
                        stability: nil
                    )
                }
            }
        }

        // Fully-specified ordering: support desc, intent size asc,
        // then lexicographic intent as the stable key.
        var concepts = Array(byIntent.values)
        concepts.sort { lhs, rhs in
            if lhs.support != rhs.support { return lhs.support > rhs.support }
            if lhs.intent.count != rhs.intent.count {
                return lhs.intent.count < rhs.intent.count
            }
            return lhs.intent.lexicographicallyPrecedes(rhs.intent)
        }
        if concepts.count > maxConcepts {
            concepts.removeLast(concepts.count - maxConcepts)
        }

        // When a stability budget is set, estimate stability for each
        // emitted concept. Zero budget leaves `stability` nil.
        if stabilityBudget > 0 {
            concepts = concepts.map { concept in
                FormalConcept(
                    extent: concept.extent,
                    intent: concept.intent,
                    support: concept.support,
                    stability: StabilityEstimator.estimate(
                        concept: concept,
                        context: context,
                        budget: stabilityBudget,
                        seed: stabilitySeed
                    )
                )
            }
        }

        return concepts
    }
}

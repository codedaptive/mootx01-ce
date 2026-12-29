// ConceptCoverDeltas.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

/// Structural lens over the concept order: the set of cover deltas
/// over an emitted concept set.
///
/// For each pair (A, B) where A.intent is a strict subset of B.intent
/// and no intermediate concept C in the input list has intent strictly
/// between A.intent and B.intent, one `CoverDelta` is emitted:
/// `lowerIntent = A.intent`, `addedAttributes = B.intent − A.intent`.
///
/// This is **NOT an implication basis**. A cover delta from A to B does
/// NOT assert that every row containing A.intent also contains
/// B.intent's additional attributes. Rows outside B's extent may carry
/// A's attributes without carrying the delta. For sound logical
/// implications, use `ConceptImplications.conceptImplications(over:context:maxImplications:maxPremiseSize:)`.
///
/// Compute via `ConceptCoverDeltas.covering(concepts:)`.
public struct ConceptCoverDeltas: Sendable {
    /// Cover deltas sorted by lowerIntent size ascending, then
    /// addedAttributes size ascending, then lexicographic lowerIntent,
    /// then lexicographic addedAttributes. Ordering is fully specified
    /// and deterministic.
    public let coverDeltas: [CoverDelta]

    public init(coverDeltas: [CoverDelta]) {
        self.coverDeltas = coverDeltas
    }

    /// Compute cover deltas over a bounded concept set.
    ///
    /// For each pair (A, B) where A.intent ⊂ B.intent (strict), emits
    /// one `CoverDelta(lowerIntent: A.intent, addedAttributes: B.intent − A.intent)`
    /// when no concept C in the list has A.intent ⊂ C.intent ⊂ B.intent
    /// (the cover condition). Cost is O(n²·m) where n = `concepts.count`
    /// and m = average intent size — acceptable because `n` is bounded
    /// by `maxConcepts`.
    ///
    /// - Parameter concepts: the concept set from `BoundedConceptMiner`.
    ///   Empty input returns empty cover deltas.
    /// - Returns: cover deltas, deterministically ordered.
    public static func covering(concepts: [FormalConcept]) -> ConceptCoverDeltas {
        guard concepts.count >= 2 else { return ConceptCoverDeltas(coverDeltas: []) }

        // Sort by intent size ascending; equal sizes fall back to
        // lexicographic intent for a stable sort key.
        let sorted = concepts.sorted {
            if $0.intent.count != $1.intent.count {
                return $0.intent.count < $1.intent.count
            }
            return $0.intent.lexicographicallyPrecedes($1.intent)
        }
        let intentSets = sorted.map { Set($0.intent) }

        var coverDeltas: [CoverDelta] = []

        for i in 0..<sorted.count {
            for j in (i + 1)..<sorted.count {
                let si = intentSets[i]
                let sj = intentSets[j]

                // si must be a strict subset of sj.
                guard si.count < sj.count, si.isSubset(of: sj) else { continue }

                // Cover condition: no intermediate concept at k with
                // si ⊂ sk ⊂ sj. k ranges (i+1)..<j; any concept with
                // intent strictly between si and sj in set order must
                // have size strictly between si.count and sj.count, and
                // after sorting by size those concepts appear at indices
                // between i and j.
                var hasIntermediate = false
                for k in (i + 1)..<j {
                    let sk = intentSets[k]
                    if sk.count > si.count, sk.count < sj.count,
                       si.isSubset(of: sk), sk.isSubset(of: sj) {
                        hasIntermediate = true
                        break
                    }
                }

                if !hasIntermediate {
                    coverDeltas.append(CoverDelta(
                        lowerIntent: si,
                        addedAttributes: sj.subtracting(si)
                    ))
                }
            }
        }

        // Fully-specified sort for determinism.
        coverDeltas.sort { lhs, rhs in
            if lhs.lowerIntent.count != rhs.lowerIntent.count {
                return lhs.lowerIntent.count < rhs.lowerIntent.count
            }
            if lhs.addedAttributes.count != rhs.addedAttributes.count {
                return lhs.addedAttributes.count < rhs.addedAttributes.count
            }
            let lp = lhs.lowerIntent.sorted(), rp = rhs.lowerIntent.sorted()
            if lp != rp { return lp.lexicographicallyPrecedes(rp) }
            return lhs.addedAttributes.sorted().lexicographicallyPrecedes(rhs.addedAttributes.sorted())
        }

        return ConceptCoverDeltas(coverDeltas: coverDeltas)
    }
}

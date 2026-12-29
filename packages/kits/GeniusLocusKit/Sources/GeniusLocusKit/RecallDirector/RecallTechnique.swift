// RecallTechnique.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// One technique: a formula under its resolved parameters and the lanes it
/// proposes from (lane rank key → proposal depth). A row belongs to the
/// technique's proposal set when its rank in any of those lanes is in
/// `1...depth`.
struct RecallTechnique: Equatable, Sendable {
    let formula: RecallFormula
    let parameters: [String: Float]
    /// Lane rank key → depth. Nil = every row of the pool belongs (the
    /// hybrid and corpus-only rows, which carry no proposal membership).
    let proposeFrom: [String: Int]?
    /// The technique's own cells.
    let needs: RecallNeeds

    /// Whether slot `index` of `rows` is in this technique's proposal set.
    func proposes(_ index: Int, in rows: RecallCandidateBuffer) -> Bool {
        guard let proposeFrom else { return true }
        for (lane, depth) in proposeFrom {
            if let rank = rows.laneRank[lane]?[index], rank >= 1, rank <= depth { return true }
        }
        return false
    }

    /// Every formula of the library with its own resolved parameters and no
    /// proposal mask: what the hybrid and corpus-only rows log under the
    /// developer log (their pool is the lane lists' union).
    static func everyFormula(manifest: [String: Float], shape: [String: Float]) -> [RecallTechnique] {
        RecallFormula.allCases.map { formula in
            RecallTechnique(
                formula: formula,
                parameters: RecallRanker.parameters(for: formula, manifest: manifest, shape: shape),
                proposeFrom: nil, needs: .empty)
        }
    }
}

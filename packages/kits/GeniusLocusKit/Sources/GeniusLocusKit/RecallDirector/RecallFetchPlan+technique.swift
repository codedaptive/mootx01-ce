// RecallFetchPlan+technique.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

extension RecallFetchPlan {
    /// One technique: the formula under its parameters, its cells, and its
    /// proposal membership.
    static func technique(_ formula: RecallFormula, _ inputs: Inputs) -> RecallTechnique {
        let parameters = RecallRanker.parameters(
            for: formula, manifest: inputs.manifestParameters, shape: inputs.shapeParameters)
        let needs = cells(formula: formula, parameters: parameters, inputs)
        var proposeFrom: [String: Int] = [:]
        for signal in needs.propose {
            if let lane = signal.laneRankKey, let depth = needs.depth[signal] {
                proposeFrom[lane] = max(proposeFrom[lane] ?? 0, depth)
            }
        }
        return RecallTechnique(formula: formula, parameters: parameters, proposeFrom: proposeFrom, needs: needs)
    }
}

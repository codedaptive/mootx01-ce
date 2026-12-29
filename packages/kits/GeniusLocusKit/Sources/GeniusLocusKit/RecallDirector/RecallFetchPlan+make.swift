// RecallFetchPlan+make.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

extension RecallFetchPlan {
    /// Plan one union-best recall from its inputs.
    ///
    /// The selected formula is the Shape's, else the door's nibble when
    /// non-zero, else the manifest's `recall_formula`, else the scoring
    /// strategy's default. A reserved nibble is refused (the stage
    /// `recall_formula_by_door` is recorded) and the next source applies.
    /// One technique in normal mode; every formula of the library under the
    /// developer log, the selected one at `selected`.
    static func make(_ inputs: Inputs) -> RecallFetchPlan {
        var degraded: [String] = []
        var doorFormula: RecallFormula? = nil
        if inputs.shapeFormula == nil, let word = inputs.byDoor,
           let door = inputs.door.flatMap({ doorIndex[$0] }) {
            do {
                doorFormula = try byDoorFormula(word, door: door)
            } catch {
                degraded.append(byDoorMetaKey)
            }
        }
        let formula = inputs.shapeFormula ?? doorFormula ?? inputs.manifestFormula
            ?? RecallFormula.unionBestDefault(for: inputs.scoring)

        let techniques: [RecallTechnique]
        let selected: Int
        if inputs.developerLog {
            techniques = RecallFormula.allCases.map { technique($0, inputs) }
            selected = RecallFormula.allCases.firstIndex(of: formula) ?? 0
        } else {
            techniques = [technique(formula, inputs)]
            selected = 0
        }
        let needs = techniques.reduce(RecallNeeds.empty) { $0.union($1.needs) }
        return RecallFetchPlan(
            techniques: techniques, selected: selected, needs: needs,
            frontierK: inputs.frontierK, fetchKey: inputs.fetchKey, degradedStages: degraded)
    }
}

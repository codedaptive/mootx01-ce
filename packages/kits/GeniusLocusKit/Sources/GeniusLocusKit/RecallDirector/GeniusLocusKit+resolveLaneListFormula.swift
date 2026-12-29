import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Resolve the Ranker formula for a hybrid or corpus-only recall: the
    /// Shape's `formula`, else the estate manifest (`recall_formula.<wing>`
    /// for the frame's wing, then `recall_formula`), else the scoring
    /// strategy's lane-list default (`RecallFormula.laneListDefault(for:)`),
    /// with its parameter table (the formula's defaults, then the manifest's
    /// `recall_formula_params`, then the Shape's). The unionBest equivalent
    /// is step 5.45.
    internal func resolveLaneListFormula(
        estate: LocusKit.Estate, request: GLKRecallRequest
    ) async -> (formula: RecallFormula, parameters: [String: Float], manifest: [String: Float]) {
        let manifest = await provisionedRecallFormula(estate: estate, frame: request.frame)
        let formula = request.recallShape?.resolvedFormula
            ?? manifest.formula
            ?? RecallFormula.laneListDefault(for: request.scoring)
        let parameters = RecallRanker.parameters(
            for: formula, manifest: manifest.parameters,
            shape: request.recallShape?.formulaParameters ?? [:])
        return (formula, parameters, manifest.parameters)
    }
}

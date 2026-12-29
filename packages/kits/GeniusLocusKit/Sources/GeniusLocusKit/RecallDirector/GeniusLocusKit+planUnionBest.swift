// GeniusLocusKit+planUnionBest.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {
    /// The plan of one union-best request: the
    /// manifest's formula, parameters and by-door word, the sketch's lanes,
    /// the developer log, the span source.
    func planUnionBest(
        handle: EstateHandle, estate: LocusKit.Estate, request: GLKRecallRequest, frontierK: Int,
        sketch: RecallQuerySketch, laneWeight: (String) -> Float, key: RecallFetchKey
    ) async -> RecallFetchPlan {
        let manifest = await provisionedRecallFormula(estate: estate, frame: request.frame)
        let byDoor = await provisionedRecallFormulaByDoor(estate: estate, frame: request.frame)
        let inputs = RecallFetchPlan.Inputs(
            frontierK: frontierK, scoring: request.scoring, hydration: request.frame.hydrationLevel,
            shapeFormula: request.recallShape?.resolvedFormula,
            shapeParameters: request.recallShape?.formulaParameters ?? [:],
            door: request.door, byDoor: byDoor,
            manifestFormula: manifest.formula, manifestParameters: manifest.parameters,
            developerLog: developerLogPath(for: handle, door: request.door) != nil,
            rerankApply: request.rerankDirective?.action == .apply,
            corpusPresent: corpusKits[handle] != nil, vectorStorePresent: vectorStores[handle] != nil,
            hasQueryText: sketch.queryText?.isEmpty == false,
            queryEngramPresent: sketch.queryEngram != nil,
            queryFingerprintPresent: sketch.queryFingerprint != nil,
            scopeNamed: namesWingScope(request.frame.filterChain),
            spanAvailable: spanRerankSources[handle] != nil && laneWeight(RecallShape.SignalKey.encoder) != 0,
            fetchKey: key, lexicalDepth: key.lexicalDepth)
        return RecallFetchPlan.make(inputs)
    }
}

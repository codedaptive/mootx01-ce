// GeniusLocusKit+planAndFetchUnionBest.swift — GeniusLocusKit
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
    /// Sketch, plan and fetch one union-best request with no cache: the
    /// director's cold path, and the fetch tests' entry. The sketch's
    /// degraded stages lead the record's (a degraded record is never cached).
    func planAndFetchUnionBest(
        _ handle: EstateHandle, _ request: GLKRecallRequest, frontierK: Int, bm25ListCap: Int, now: Date
    ) async throws -> (plan: RecallFetchPlan, fetched: RecallFetched) {
        let estate = try estate(for: handle)
        let weights = await unionBestLaneWeights(estate: estate, request: request)
        let key = unionBestFetchKey(handle: handle, request: request, frontierK: frontierK, bm25ListCap: bm25ListCap,
                                    laneWeights: weights.table)
        let (sketch, sketchStages) = await unionBestSketch(request: request, handle: handle, now: now)
        let plan = await planUnionBest(handle: handle, estate: estate, request: request, frontierK: frontierK,
                                       sketch: sketch, laneWeight: weights.resolve, key: key)
        var fetched = try await recallFetch(plan: plan, request: request, sketch: sketch, estate: estate,
                                            handle: handle, laneWeight: weights.resolve, now: now)
        if !sketchStages.isEmpty {
            fetched.degradedStages = sketchStages + fetched.degradedStages
            fetched.transientFailure = true
        }
        return (plan, fetched)
    }
}

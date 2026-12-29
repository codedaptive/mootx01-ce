// GeniusLocusKit+unionBestLaneWeights.swift — GeniusLocusKit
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
    /// The request's lane-weight resolver and its explicit table: a key the
    /// Shape names wins, else the provisioned estate default (manifest
    /// `lane_weights`), else `RecallShape.defaultWeight(for:)` (1.0 for every
    /// key but `signal:vector`, which is 0).
    func unionBestLaneWeights(
        estate: LocusKit.Estate, request: GLKRecallRequest
    ) async -> (resolve: @Sendable (String) -> Float, table: [String: Float]) {
        let provisioned = await provisionedLaneWeights(estate: estate)
        let shaped = request.recallShape?.laneWeights ?? [:]
        let table = provisioned.merging(shaped) { _, shape in shape }
        return ({ key in table[key] ?? RecallShape.defaultWeight(for: key) }, table)
    }
}

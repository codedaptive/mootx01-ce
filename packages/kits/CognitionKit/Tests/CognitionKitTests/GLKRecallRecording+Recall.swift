// GLKRecallRecording+Recall.swift
//
// A recorded recall replayed as the GLK recall result for its request.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

extension GLKRecallRecording.Recall {
    func result(for request: GLKRecallRequest) -> GLKRecallResult {
        let anchor = anchorUDC.map { QueryLatticeAnchor.Anchor(udcCode: $0, qid: anchorQID ?? "") }
        return GLKRecallResult(
            request: request,
            plan: RecallPlan(effectiveMode: request.mode, frontierK: 64, weights: .uniform),
            unionProfile: nil,
            hits: hits.map {
                RecallHit(id: $0.id, drawer: $0.drawer, sources: Set($0.sources),
                          score: $0.score.vectorValue, explanation: [])
            },
            degradedStages: [], laneRanks: [:], queryLatticeAnchor: anchor)
    }
}

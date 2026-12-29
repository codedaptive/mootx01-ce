// makeRecallResult.swift
//
// A GLK recall result for `request` carrying `hits`, with a uniform plan.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

func makeRecallResult(
    request: GLKRecallRequest,
    hits: [RecallHit],
    crossEncoder: CrossEncoderReport? = nil
) -> GLKRecallResult {
    GLKRecallResult(
        request: request,
        plan: RecallPlan(effectiveMode: request.mode, frontierK: 64, weights: .uniform),
        unionProfile: nil, hits: hits, degradedStages: [], laneRanks: [:],
        queryLatticeAnchor: nil, crossEncoder: crossEncoder)
}

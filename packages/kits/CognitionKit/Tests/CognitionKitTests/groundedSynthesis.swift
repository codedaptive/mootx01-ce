// groundedSynthesis.swift
//
// A GroundedSynthesis recipe whose hybrid recall is a fake, for the telemetry suites.

import Foundation
@testable import CognitionKit

/// GroundedSynthesis with a fake hybrid recall returning drawers for `contents`
/// in one room, filed one second apart from `telemetryCaptureNow`.
/// The fake emits no NeuronKit metric.
func groundedSynthesis(over contents: [String]) -> GroundedSynthesis {
    var recipe = GroundedSynthesis()
    recipe.hybridRecallHook = fakeHybridRecall(contents.enumerated().map { index, text in
        makeTestDrawer(content: text, parentNodeId: "test-node",
                       filedAt: telemetryCaptureNow.addingTimeInterval(Double(index)))
    })
    return recipe
}

// CoreAIEntrypointActor+CoreAI.swift
//
// The production load of the Core AI model: it builds the call gate and the
// asset loader and hands both to the actor's generic init.

import Foundation
import CorpusKit

import CoreAI

extension CoreAIEntrypointActor where Model == AIModel, Function == InferenceFunction {
    static func load(_ assets: [CoreAIEntrypointAsset], modelID: String, computeUnit: ComputePlacement.Unit,
                     policy: EngineLoadPolicy = .live, bounds: CoreAICallBounds = .live) async throws
        -> [CoreAIEntrypointModel] {
        let (loaded, placement) = try await policy.load(
            assets.map(\.url), modelID: modelID, requesting: computeUnit
        ) { unit -> [Loaded] in
            var loaded: [Loaded] = []
            for asset in assets {
                loaded.append(try await CoreAICallGate.offPool { try await Self.open(asset, unit: unit) })
            }
            return loaded
        }
        return zip(assets, loaded).map { asset, loaded in
            CoreAIEntrypointModel(
                modelID: modelID, inputNames: asset.inputNames, outputName: asset.outputName,
                requestedUnit: computeUnit, policy: policy, gate: CoreAICallGate(modelID: modelID, bounds: bounds),
                loaded: loaded, placement: placement, open: { _ in
                    try await Self.engineReattempt(asset, policy: policy)
                })
        }
    }
}

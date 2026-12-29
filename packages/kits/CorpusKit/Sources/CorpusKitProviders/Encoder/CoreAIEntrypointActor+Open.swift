// CoreAIEntrypointActor+Open.swift
//
// One load attempt of the Core AI encoder model and the entrypoint check it
// and the lookup share.

import Foundation
import CorpusKit
import ModelRuntimeKitProviders

import CoreAI

extension CoreAIEntrypointActor where Model == AIModel, Function == InferenceFunction {

    static func open(_ asset: CoreAIEntrypointAsset, unit: ComputePlacement.Unit) async throws -> Loaded {
        CoreAIModelOpens.noteAttempt()
        let model = try await AIModel(contentsOf: asset.url, options: unit.specializationOptions)
        let ladder: ShapeLadder
        do {
            ladder = try ShapeLadder(entrypointNames: model.functionNames, prefix: asset.functionPrefix)
        } catch {
            throw EncoderError.loadFailed("\(asset.url.lastPathComponent): \(error)")
        }
        let probe = try validatedFunction(
            named: ladder.entrypointName(for: ladder.smallest), inputNames: asset.inputNames,
            outputName: asset.outputName, lookup: model.loadFunction(named:))
        return (model, ladder, probe)
    }

    static func engineAttempt(_ asset: CoreAIEntrypointAsset) async throws -> Loaded {
        do {
            guard let engineGuard = CoreAIModelLoad.engineGuard else { return try await open(asset, unit: .neuralEngine) }
            return try await engineGuard.compile(asset.url) { try await open(asset, unit: .neuralEngine) }
        } catch let refusal as CoreAIEngineRefusal {
            throw EncoderError.engineRefused(refusal.description)
        } catch let error as EncoderError {
            throw error
        } catch {
            throw EncoderError.loadFailed("\(asset.url.lastPathComponent): \(error)")
        }
    }

    static func engineReattempt(_ asset: CoreAIEntrypointAsset, policy: EngineLoadPolicy) async throws -> Loaded {
        try policy.skipMissingEngineEntry(asset.url)
        return try await engineAttempt(asset)
    }

    static func validatedFunction(named name: String, inputNames: [String], outputName: String,
                                  lookup: (String) throws -> InferenceFunction?) throws -> InferenceFunction {
        guard let function = try lookup(name) else {
            throw EncoderError.loadFailed("no entrypoint '\(name)'")
        }
        let inputs = Set(function.descriptor.inputNames)
        for input in inputNames where !inputs.contains(input) {
            throw EncoderError.loadFailed("entrypoint '\(name)': inputs \(inputs.sorted()) lack '\(input)'")
        }
        guard function.descriptor.outputNames.contains(outputName) else {
            throw EncoderError.loadFailed(
                "entrypoint '\(name)': outputs \(function.descriptor.outputNames) lack '\(outputName)'")
        }
        return function
    }
}

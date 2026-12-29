// EngineLoadPolicy+Load.swift
//
// The encoders' load: one walk down ModelRuntimeKit's compute ladder, and
// the walk's errors mapped to `EncoderError`.

import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import CorpusKit

extension EngineLoadPolicy {

    /// The fallback reason of a model that asked for the engine and was
    /// started on the GPU by `gpuOnly`.
    static let gpuOnlyReason = "MOOTX01_ENCODER_UNIT=gpu"

    /// One walk of `assets` down ModelRuntimeKit's compute ladder from
    /// `requested`, returning the loaded value and its placement. Only the
    /// engine rung is retried: ModelRuntimeKit's same-rung retry tries it again
    /// after each `backoff` delay (`engineRetryDelays`), so a transient engine
    /// refusal never re-walks the GPU or CPU rungs, and only the last try's
    /// refusal walks on or, under the `.wait` rule, ends the load.
    func load<T: Sendable>(
        _ assets: [URL], modelID: String, requesting requested: ComputePlacement.Unit,
        _ attempt: @Sendable (ComputePlacement.Unit) async throws -> T
    ) async throws -> (T, ComputePlacement) {
        let preferred: ComputePlacement.Unit = gpuOnly && requested == .neuralEngine ? .gpu : requested
        let recorder = ModelPlacements()
        do {
            let value = try await CoreAIModelLoad.load(
                assets, name: modelID, preferring: preferred.modelComputeUnit, recordingIn: recorder,
                rule: refusalRule, gpuFirst: [], startUnit: nil, refusedInProcess: refusedInProcess,
                noteRefusal: noteRefusal, cacheRoot: cacheRoot, engineRetryDelays: backoff
            ) { options in
                guard let unit = preferred.fallbackOrder.first(where: { $0.specializationOptions == options }) else {
                    throw EncoderError.loadFailed("\(modelID): no compute unit asks for \(options)")
                }
                return try await attempt(unit)
            }
            let placement = placement(recorder.all().first { $0.model == modelID },
                                      requested: requested, preferred: preferred)
            return (value, placement)
        } catch {
            if ModelCompileAhead.pinnedUnit != nil { throw error }
            throw Self.loadError(error, modelID: modelID, assets: assets)
        }
    }

    private static func loadError(_ error: any Error, modelID: String, assets: [URL]) -> any Error {
        switch error {
        case let refusal as ModelEngineRefusal: EncoderError.engineRefused(refusal.reason)
        case let refusal as CoreAIEngineRefusal: EncoderError.engineRefused(refusal.description)
        case is EncoderError, is CancellationError, is ModelCompileAhead.Waiting: error
        case let noRung as ModelComputeLadder.NoRung: EncoderError.modelUnavailable("\(modelID): \(noRung.reason)")
        case RuntimeFailure.unavailableBackend: EncoderError.modelUnavailable("\(modelID): \(error)")
        default: EncoderError.loadFailed("\(assets.map(\.lastPathComponent).joined(separator: ", ")): \(error)")
        }
    }
}

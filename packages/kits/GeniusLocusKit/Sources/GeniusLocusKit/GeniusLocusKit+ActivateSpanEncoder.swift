// GeniusLocusKit+ActivateSpanEncoder.swift

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

public extension GeniusLocusKit {

    func activateSpanEncoder(for handle: EstateHandle, seedIfAbsent: Bool) async {
        guard spanEncoderLaneDeadCause(for: handle) == nil else { return }
        // The open this activation belongs to, read before the first await.
        let openGeneration = derivedRebuildGenerations[handle]
        let replacesRegistered = spanEncoders[handle] != nil
        // Seed before reading, at open only. The span rows are the
        // span-encode standing signal's work and drain in the background, so
        // the open stays fast.
        if seedIfAbsent { await seedEncoderRowAtOpen(for: handle) }
        guard let spec = await activationEncoderSpec(for: handle) else { return }
        guard let directory = modelDirectoryResolver.encoderModelDirectory(for: spec.modelID) else {
            logEncoderLaneOff(handle, since: openGeneration,
                              reason: "no model directory for \(spec.modelID); no span encoder registered and recall runs lexical-only")
            return
        }
        let batch = await provisionedEncoderBatch(for: handle)
        // The lane can go off, or the open change, during the batch read: no load starts then.
        guard activationOpenIsLive(handle, openGeneration) else { return }
        guard let loaded = await loadSpanEncoder(
            for: handle, spec: spec, unit: encoderComputeUnits.compute, step: "load", directory: directory,
            batch: batch, openGeneration: openGeneration) else { return }
        let encoder = watchedSpanEncoder(loaded, for: handle, openGeneration: openGeneration)
        let (threads, unit) = await activationPlacement(of: encoder)
        let head = await provisionedEncoderHead(for: handle)
        guard activationOpenIsLive(handle, openGeneration), replacesRegistered || spanEncoders[handle] == nil else { return }
        GLKLog.kit.notice(
            "encoder: \(spec.modelID, privacy: .public) batch \(batch, privacy: .public) threads \(threads, privacy: .public) unit \(unit, privacy: .public) (the thread setting is recorded, not applied) (estate: \(handle.estateUUID, privacy: .public))"
        )
        registerSpanEncoder(encoder, for: handle)
        // The recall stage reads spans from the estate's VectorStore under
        // the encoder's model id; without a registered store there is
        // nothing to rerank against, so only the duty-side encoder stays.
        if let store = vectorStores[handle] {
            registerSpanRerank(SpanEncoderQuerySeam(encoder: encoder),
                               spanVectors: SynapseSpanVectorReader(store: store),
                               head: head, for: handle)
        } else {
            GLKLog.kit.warning(
                "encoder: no vector store registered; span rerank stage not registered (estate: \(handle.estateUUID, privacy: .public))"
            )
        }
        GLKLog.kit.info(
            "encoder: activated \(spec.modelID, privacy: .public) on \(unit, privacy: .public) from \(directory.path, privacy: .public) (estate: \(handle.estateUUID, privacy: .public))"
        )
    }
}

extension GeniusLocusKit {

    /// Whether the open `openGeneration` names is still `handle`'s open and
    /// its encoder lane is not off: activation loads and registers only then.
    private func activationOpenIsLive(_ handle: EstateHandle, _ openGeneration: UInt64?) -> Bool {
        isSameOpen(handle, openGeneration) && spanEncoderLaneDeadCause(for: handle) == nil
    }

    /// The thread setting and compute unit the activation line names. The
    /// thread setting is read and named, not applied: Core AI schedules the
    /// span encoder's work (`SpanEncoderThreads`). The unit the model was
    /// loaded for is printed so a fallback is never silent; an encoder with
    /// no unit choice prints `default`.
    private func activationPlacement(of encoder: any SpanEncoder) async -> (threads: String, unit: String) {
        let threads = SpanEncoderThreads.configured(
            environment: testEncoderEnvironment ?? ProcessInfo.processInfo.environment)
            .map(String.init) ?? "unset"
        return (threads, await encoder.computePlacement()?.description ?? "default")
    }
}

// GeniusLocusKit+spanEncoder.swift
//
// The span encoder a lane uses (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    /// Returns the live recall encoder or, for a distinct bulk unit, shares one load and
    /// holds its encoder until close. `now` starts and checks the cross encoder's doubling
    /// back-off after a transient bulk failure; requests before the retry time return nil.
    func spanEncoder(for handle: EstateHandle, lane: EncoderLane, now: Date) async -> (any SpanEncoder)? {
        guard let recall = spanEncoders[handle], !(recall is DeadSpanEncoderLane) else { return nil }
        guard lane == .bulk, !encoderComputeUnits.sharesOneEncoder else { return recall }
        let failures: Int
        switch bulkSpanEncoders[handle] {
        case .loaded(let encoder): return encoder
        case .loading(let task, _, _): return await joinBulkSpanEncoderLoad(task, for: handle)
        case .failed(let count, let retryAt):
            guard now >= retryAt else { return nil }
            failures = count
        case nil: failures = 0
        }
        let spec = recall.spec
        let unit = encoderComputeUnits.unit(for: .bulk)
        let openGeneration = derivedRebuildGenerations[handle]
        guard let directory = modelDirectoryResolver.encoderModelDirectory(for: spec.modelID) else {
            logEncoderLaneOff(handle, since: openGeneration,
                              reason: "no model directory for \(spec.modelID); the bulk lane on \(unit.rawValue) has no encoder")
            return nil
        }
        let task = Task<BulkSpanEncoderLoad, Never> {
            let batch = await self.provisionedEncoderBatch(for: handle)
            guard self.isSameOpen(handle, openGeneration), self.spanEncoderLaneDeadCause(for: handle) == nil
            else { return .withdrawn }
            let loaded = await self.loadSpanEncoder(
                for: handle, spec: spec, unit: unit, step: "bulk lane load", directory: directory,
                batch: batch, openGeneration: openGeneration)
            guard self.isSameOpen(handle, openGeneration), self.spanEncoderLaneDeadCause(for: handle) == nil
            else { return .withdrawn }
            guard let encoder = loaded else { return .failed }
            let placement = await encoder.computePlacement()?.description ?? "default"
            guard self.isSameOpen(handle, openGeneration), self.spanEncoderLaneDeadCause(for: handle) == nil
            else { return .withdrawn }
            GLKLog.kit.notice(
                "encoder: \(spec.modelID, privacy: .public) bulk lane requested \(unit.rawValue, privacy: .public), loaded on \(placement, privacy: .public) (estate: \(handle.estateUUID, privacy: .public))"
            )
            return .loaded(self.watchedSpanEncoder(encoder, for: handle, openGeneration: openGeneration))
        }
        bulkSpanEncoders[handle] = .loading(task, failures: failures, startedAt: now)
        return await joinBulkSpanEncoderLoad(task, for: handle)
    }
}

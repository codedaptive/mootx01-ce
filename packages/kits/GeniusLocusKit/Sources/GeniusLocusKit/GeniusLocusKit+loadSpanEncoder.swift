// GeniusLocusKit+loadSpanEncoder.swift
//
// One span-encoder load for an estate's lane: the activation load and the
// bulk lanes' own load both go through it, so a lane-fatal load error turns
// the lane off the same way from either.

import Foundation
import CorpusKit
import CorpusKitProviders

extension GeniusLocusKit {

    func loadSpanEncoder(
        for handle: EstateHandle, spec: EncoderModelSpec, unit: ComputePlacement.Unit, step: String,
        directory: URL, batch: Int, openGeneration: UInt64?
    ) async -> (any SpanEncoder)? {
        do {
            if let spanEncoderMaker { return try await spanEncoderMaker(spec, unit, directory, batch) }
            return try await SpanEncoderFactory.make(
                spec: spec, modelDirectory: directory, batchSize: batch,
                runtimeAccounting: runtimeAccountingContext, computeUnit: unit)
        } catch let error as EncoderError where SpanEncoderLaneFault.isLaneFatal(error) {
            turnSpanEncoderLaneOff(for: handle, openGeneration: openGeneration, spec: spec,
                                   cause: Self.spanEncoderLaneCause(step: step, error))
        } catch {
            GLKLog.kit.warning(
                "encoder: \(spec.modelID, privacy: .public) \(step, privacy: .public) on \(unit.rawValue, privacy: .public) unavailable (\(String(describing: error), privacy: .public)); a later request may load again (estate: \(handle.estateUUID, privacy: .public))"
            )
        }
        return nil
    }
}

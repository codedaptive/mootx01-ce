import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - GeniusLocusKit extension (standing signal entry point)

public extension GeniusLocusKit {

    func runSpanEncodeBatch(handle: EstateHandle, now: Date) async throws -> Int {
        try await spanEncodeBatchOutcome(handle: handle, now: now).units
    }

    internal func spanEncodeBatchOutcome(handle: EstateHandle, now: Date) async throws -> (units: Int, gaveWay: Bool) {
        guard let store = vectorStores[handle], await spanEncodeLaneOffReason(for: handle) == nil else { return (0, false) }
        let limit = await provisionedEncoderBatch(for: handle)
        return try await spanEncodeBatchOutcome(
            handle: handle, encoder: await spanEncoder(for: handle, lane: .bulk, now: now),
            store: store, limit: limit, now: now)
    }

    func runSpanEncodeBatch(
        handle: EstateHandle,
        encoder: (any SpanEncoder)?,
        store: VectorStore,
        limit: Int = SpanEncodeDuty.defaultBatchSize,
        now: Date
    ) async throws -> Int {
        try await spanEncodeBatchOutcome(handle: handle, encoder: encoder, store: store, limit: limit, now: now).units
    }

    internal func spanEncodeBatchOutcome(
        handle: EstateHandle,
        encoder: (any SpanEncoder)?,
        store: VectorStore,
        limit: Int,
        now: Date
    ) async throws -> (units: Int, gaveWay: Bool) {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        guard let encoder, spanEncoderLaneDeadCause(for: handle) == nil else { return (0, false) }
        let laneEncoder = watchedSpanEncoder(encoder, for: handle, openGeneration: openGeneration)
        return try await withDeferredDutyCheckpoints(handle) { [self] in
            try await spanEncodeBatchBody(
                handle: handle, openGeneration: openGeneration, encoder: laneEncoder, store: store, limit: limit, now: now)
        }
    }

    private func spanEncodeBatchBody(
        handle: EstateHandle,
        openGeneration: UInt64?,
        encoder: (any SpanEncoder)?,
        store: VectorStore,
        limit: Int,
        now: Date
    ) async throws -> (units: Int, gaveWay: Bool) {
        let estateObj = try estate(for: handle)
        let result = try await SpanEncodeDuty.encodeBatch(
            estate: estateObj, encoder: encoder, store: store, limit: limit, gate: foregroundGate, now: now)
        if isSameOpen(handle, openGeneration) {
            spanEncodeFailing[handle] = SpanEncodeFailing(batch: result)
        }
        if !result.encodedSourceIDs.isEmpty {
            try await foldContainerCentroidSources(handle, sourceIDs: result.encodedSourceIDs, freshlyEncoded: true, now: now)
        }
        let facts = try await runFactVectorBatch(
            handle: handle, encoder: encoder, store: store, limit: limit, now: now)
        return (result.encoded + facts.encoded + facts.reclaimed, result.gaveWay || facts.gaveWay)
    }
}

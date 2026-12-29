import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    func runFactVectorBatch(
        handle: EstateHandle,
        encoder: (any SpanEncoder)?,
        store: VectorStore,
        limit: Int,
        now: Date
    ) async throws -> FactVectorBatchResult {
        let openGeneration = derivedRebuildGenerations[handle]
        let estate = try estate(for: handle)
        guard let encoder else { return FactVectorBatchResult(encoded: 0, reclaimed: 0, failed: 0) }
        let busyAtEntry = foregroundGate.isBusy
        let sweep = busyAtEntry
            ? (reclaimed: 0, failed: 0)
            : try await sweepRetiredFactVectors(handle, store: store, limit: limit, openGeneration: openGeneration)
        guard isSameOpen(handle, openGeneration) else {
            return FactVectorBatchResult(encoded: 0, reclaimed: sweep.reclaimed, failed: sweep.failed)
        }
        let cursor = factVectorCursors[handle]
        var pending = try await estate.factVectorDebtBatch(limit: limit, afterFactID: cursor)
        if pending.isEmpty, cursor != nil {
            pending = try await estate.factVectorDebtBatch(limit: limit)
        }
        guard !busyAtEntry, !foregroundGate.isBusy else {
            return FactVectorBatchResult(
                encoded: 0, reclaimed: sweep.reclaimed, failed: sweep.failed, gaveWay: !pending.isEmpty)
        }
        let paid = try await encodeFactVectors(
            handle, estate: estate, facts: pending, encoder: encoder, store: store, now: now,
            openGeneration: openGeneration, gate: foregroundGate)
        if isSameOpen(handle, openGeneration) {
            if pending.isEmpty {
                factVectorCursors[handle] = nil
            } else if let attempted = paid.lastAttemptedID {
                let wrapped = attempted == pending.last?.id && pending.count < limit
                factVectorCursors[handle] = wrapped ? nil : attempted
            }
        }
        return FactVectorBatchResult(
            encoded: paid.encoded, reclaimed: sweep.reclaimed, failed: sweep.failed + paid.failed,
            gaveWay: paid.gaveWay)
    }

    private func sweepRetiredFactVectors(
        _ handle: EstateHandle, store: VectorStore, limit: Int, openGeneration: UInt64?
    ) async throws -> (reclaimed: Int, failed: Int) {
        let sweepCursor = retiredFactSweepCursors[handle]
        var sweep = try await reclaimRetiredFactVectors(
            handle, store: store, limit: limit, afterFactID: sweepCursor)
        if sweep.read == 0, sweepCursor != nil, isSameOpen(handle, openGeneration) {
            sweep = try await reclaimRetiredFactVectors(handle, store: store, limit: limit, afterFactID: nil)
        }
        if isSameOpen(handle, openGeneration) {
            retiredFactSweepCursors[handle] = sweep.read < limit ? nil : sweep.lastID
        }
        return (sweep.reclaimed, sweep.failed)
    }
}

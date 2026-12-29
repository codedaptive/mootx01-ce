import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// Pay every owed fact now: the reindex pass (`reindexMissing`), the deferred-pass exits
    /// and the palace import tail. Walks the retired holders once, deleting their rows, then
    /// the whole fact debt once with the bulk lane's watched encoder, `encoder_batch` per page;
    /// a failed page does not hold back the ones behind it. Returns 0 at once with no vector
    /// store, or while the span-encode lane is off (`spanEncodeLaneOffReason`): no activation
    /// attempt, no sweep, no reads. Throws `CancellationError` between pages when cancelled,
    /// and `estateNotOpen` for a stale handle before anything is read.
    ///
    /// - Returns: the number of facts whose vectors were written.
    public func encodeOwedFactVectors(_ handle: EstateHandle, now: Date) async throws -> Int {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        guard let store = vectorStores[handle], await spanEncodeLaneOffReason(for: handle) == nil else { return 0 }
        let limit = await provisionedEncoderBatch(for: handle)
        var sweepCursor: String? = nil
        while true {
            // A cancelled pass (the detached import-tail pass on estate
            // close) stops between pages; what it did not reach stays in
            // its set for the duty.
            try Task.checkCancellation()
            let sweep = try await reclaimRetiredFactVectors(
                handle, store: store, limit: limit, afterFactID: sweepCursor)
            guard let last = sweep.lastID else { break }
            sweepCursor = last
        }
        // A bulk lane: the encoder on `encoder.bulk_compute_unit` (the recall
        // lane's own while the two units match); none while the lane is dead.
        // The bulk lanes' own encoder comes watched; the recall lane's may
        // have been registered raw (`registerSpanEncoder`), so it is watched
        // here, a no-op on one already watched.
        guard let bulk = await spanEncoder(for: handle, lane: .bulk, now: now) else { return 0 }
        let encoder = watchedSpanEncoder(bulk, for: handle, openGeneration: openGeneration)
        return try await payOwedFactVectorPages(
            handle, estate: try estate(for: handle), encoder: encoder, store: store, limit: limit, now: now)
    }
}

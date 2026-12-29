import CorpusKit
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {

    /// The page walk of `encodeOwedFactVectors`: the whole fact debt once in
    /// id order, `limit` facts per page and per `encodeFactVectors` call,
    /// each page read after the last id of the one before, so a fact whose
    /// encode fails does not hold back the ones behind it. Each page that
    /// wrote vectors marks the `spanEncode` duty's census dirty before the
    /// next page is read, so a pass that stops part way (a throw,
    /// cancellation) leaves the census dirty for the pages it wrote. Checks
    /// for cancellation before each page and throws `CancellationError` when
    /// cancelled; reads no further page once the lane is dead. A close, or a
    /// close and reopen, during a page throws `estateNotOpen` before that
    /// page's census mark.
    ///
    /// - Returns: the number of facts whose vectors were written.
    func payOwedFactVectorPages(
        _ handle: EstateHandle,
        estate: LocusKit.Estate,
        encoder: any SpanEncoder,
        store: VectorStore,
        limit: Int,
        now: Date
    ) async throws -> Int {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        var encoded = 0
        var cursor: String? = nil
        while true {
            try Task.checkCancellation()
            if spanEncoderLaneDeadCause(for: handle) != nil { break }
            let page = try await estate.factVectorDebtBatch(limit: limit, afterFactID: cursor)
            guard let last = page.last else { break }
            cursor = last.id
            let written = try await encodeFactVectors(
                handle, estate: estate, facts: page, encoder: encoder, store: store, now: now,
                openGeneration: nil).encoded
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            if written > 0 { dutyBatchRan(.spanEncode, in: handle) }
            encoded += written
        }
        return encoded
    }
}

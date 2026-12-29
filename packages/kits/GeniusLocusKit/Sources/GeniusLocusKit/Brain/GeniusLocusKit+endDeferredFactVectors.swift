import Foundation

extension GeniusLocusKit {
    /// Close a deferral. A handle not in the registry throws `estateNotOpen`
    /// before the deferral is read. The outermost close pays every fact owed its vectors,
    /// a page of `encoder_batch` facts per encoder call (`encodeFactVectors`,
    /// the fact-vector duty's own path), so the facts the deferral filed leave
    /// it vectored, bit 14 set, as inline filing left them. With no live
    /// recall-lane encoder (none registered, or the lane dead) or no vector
    /// store nothing is paid, as inline filing paid nothing. The encoder is
    /// watched: a lane-fatal encode error turns the lane off, no further page
    /// is read once the lane is dead, and the facts not paid stay owed. Each
    /// page that wrote vectors marks the `spanEncode` duty's census dirty
    /// before the next page is read, so a close that throws part way leaves
    /// the census dirty for the pages it wrote. A close, or a close and
    /// reopen, during a page throws `estateNotOpen` before that page's census
    /// mark. An outermost close on a quiesced or draining estate closes the
    /// deferral and pays nothing, leaving the facts owed. A quiesce or drain
    /// during the close stops it before the next page: nothing further is
    /// paid, and the facts not paid stay owed. Returns the facts encoded.
    @discardableResult
    public func endDeferredFactVectors(_ handle: EstateHandle, now: Date) async throws -> Int {
        _ = try estate(for: handle)
        guard let depth = factVectorDeferrals[handle] else { return 0 }
        if depth > 1 { factVectorDeferrals[handle] = depth - 1; return 0 }
        factVectorDeferrals[handle] = nil
        switch mountStates[handle] {
        case .quiesced, .draining: return 0
        case .mounted, .unmounted, .none: break
        }
        // The open this pass belongs to, read before the first await.
        let openGeneration = derivedRebuildGenerations[handle]
        guard let store = vectorStores[handle],
              let live = await spanEncoder(for: handle, lane: .recall, now: now) else { return 0 }
        let encoder = watchedSpanEncoder(live, for: handle, openGeneration: openGeneration)
        let limit = await provisionedEncoderBatch(for: handle)
        // Read again after the awaits: a close can land between them.
        let estate = try estate(for: handle)
        var encoded = 0
        var cursor: String? = nil
        pages: while true {
            if spanEncoderLaneDeadCause(for: handle) != nil { break }
            switch mountStates[handle] {
            case .quiesced, .draining: break pages
            case .mounted, .unmounted, .none: break
            }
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

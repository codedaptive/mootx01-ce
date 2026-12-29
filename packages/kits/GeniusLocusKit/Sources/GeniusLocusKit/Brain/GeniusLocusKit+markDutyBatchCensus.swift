import SubstrateTypes

extension GeniusLocusKit {
    /// Mark the census after a batch of `kind` paid `unitsPaid` on `handle`.
    ///
    /// A batch that paid changed what its own duty owes. The census recounts
    /// a kind only after an audit write or this mark. The scope-list duties
    /// (room topics, wing lexicon) write CorpusKit tables the audit log does
    /// not carry and settle their own count scope by scope (DutyCensus.swift),
    /// so they are not marked: a mark would recount every room or wing after
    /// every batch. The anomaly sweep's batch reports what it scored itself,
    /// and a completed retrain settles its own count to 0 (`reindexCorpus`).
    /// A span-encode batch that paid a full encoder batch read full debt
    /// pages, so debt is still owed: its count drops by the units paid rather
    /// than being taken again (three counts over the estate per batch). A
    /// short batch is the signal the work is done and is counted fresh.
    ///
    /// `openGeneration` is the span generation the drain read before its first
    /// await. A close, or a close and reopen, since then throws
    /// `estateNotOpen` and marks nothing.
    func markDutyBatchCensus(
        _ kind: DutyKind, unitsPaid: Int, in handle: EstateHandle, since openGeneration: UInt64?
    ) async throws {
        guard unitsPaid > 0, !kind.settlesOwnCensus else { return }
        let fullBatch = kind == .spanEncode
            ? unitsPaid >= (await provisionedEncoderBatch(for: handle)) : false
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if fullBatch {
            dutyBatchPaid(kind, units: unitsPaid, in: handle)
        } else {
            dutyBatchRan(kind, in: handle)
        }
    }
}

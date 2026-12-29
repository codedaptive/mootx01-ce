// CorpusContentEngine+YoungGrownModelIDs.swift
//
// The young-basis settle's choice of slots. `youngGrownModelIDs` names the
// trainable slots with a young trained basis (fewer trained chunks than the
// stable threshold) and an indexed corpus grown past it: the settle retrains
// only those; a stable basis is retrained only by an explicit reindex, never
// by a settle. `settleSlotFilter` (CorpusContentEngine+SettleSlotFilter.swift)
// decides, per record, which other slots the settle's re-embed may skip.
//
// `youngGrownModelIDs` is its own function because the settle asks it twice:
// once before the reindex pass gate, and again once it holds the gate. The
// reads here await other actors, so the engine is re-entered while the settle
// is suspended and a whole reindex can run in between; only the second
// answer, taken where no pass can start, decides which slots the settle
// retrains.

extension CorpusContentEngine {
    /// The model IDs of the trained, trainable slots whose basis has fewer
    /// trained chunks than `perDocAutoRetrainStableChunkThreshold` and whose
    /// trained count is below the indexed count, in slot order. Reads metadata
    /// and at most one count; retrains nothing.
    func youngGrownModelIDs() async throws -> [String] {
        var cachedIndexedCount: Int? = nil
        var ids: [String] = []
        for slot in slots where slot.freshBasisBlob != nil {
            // An untrained slot is first-ingest territory, not settle territory.
            if slot.basisDigest == Self.untrainedDigest { continue }
            // Metadata-only read: the settle check runs after every drained
            // batch and must not load the basis payload.
            guard let trained = try await basisStore.trainedChunkCount(
                modelID: slot.provider.modelID, modelVersion: slot.provider.modelVersion),
                trained < Self.perDocAutoRetrainStableChunkThreshold
            else { continue }
            // Young basis: any growth of the indexed corpus retrains.
            let indexedCount: Int
            if let cached = cachedIndexedCount {
                indexedCount = cached
            } else {
                indexedCount = try await indexState.activeIndexedCount()
                cachedIndexedCount = indexedCount
            }
            if indexedCount > trained { ids.append(slot.provider.modelID) }
        }
        return ids
    }
}

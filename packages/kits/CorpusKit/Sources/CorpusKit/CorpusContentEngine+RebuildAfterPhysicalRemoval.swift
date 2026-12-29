// CorpusContentEngine+RebuildAfterPhysicalRemoval.swift
// Offline rebuild after physical drawer removal.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// Authoritative rebuild used only by offline estate maintenance after physical
    /// drawer removal. Removed content is each ID indexed before the rebuild that the
    /// source no longer lists as active. A physical removal journals no change, so the
    /// rebuild finds these IDs by comparing the two sets.
    ///
    /// Each removed ID's derived state ends the way the remove verb ends it. Its vector
    /// rows are deleted by exact key under every slot, trainable and stateless alike, in
    /// every claimed lane, skipping representation families another consumer also claims.
    /// Stateless slots write straight to the serving generation and `recall` does not
    /// check the source, so their rows are not covered by the shadow swap and must be
    /// deleted here; trainable slots are deleted the same way (the reason is stated at
    /// the delete below). Its passage rows are deleted, its coverage rows are cleared,
    /// and its index-state row is soft-deleted. Then BM25, basis and counts state are
    /// cleared, in that order, and surviving content is retrained and re-indexed via
    /// `reindex(now:)`.
    ///
    /// Once the deletes return, no generation of a representation this engine owns
    /// exclusively holds a row for removed content, so recall cannot return removed
    /// content before the retrain. The only thing that waits on the retrain is the
    /// trained basis, which the rebuild deletes and `reindex(now:)` recomputes from the
    /// surviving content. The retrain writes active IDs' rows into a shadow generation.
    /// At publish the model's `vector_generations` registry entry moves to that shadow
    /// generation while its `shadow_state` becomes `'pending-reclaim'` for the old
    /// generation. Publish marks no vector row, and the old generation holds rows for
    /// active IDs only, which the separate reclaim duty deletes later.
    ///
    /// `countsAdmission` is NOT acquired here because estate maintenance operates
    /// on a quiesced offline copy — no concurrent drain workers or ingest paths.
    @_spi(EstateMaintenance)
    public func rebuildAfterPhysicalRemoval(
        now: Date
    ) async throws -> CorpusPhysicalRemovalRebuildSummary {
        // Removed IDs and their unit keys are read before anything is deleted, so the
        // deletes below act on the set that detection found. Sorted for a fixed order.
        let activeIDs = try await source.activeContentIDs()
        let removedIDs = Set(try await indexedContentIDs()).subtracting(activeIDs).sorted()
        var removedUnitKeys: [String] = []
        for id in removedIDs {
            removedUnitKeys.append(contentsOf: try await unitKeys(for: id).sorted())
        }
        // One batched delete of the removed IDs' rows under every slot, trainable included.
        // These are the same keys `deleteDerivedRows` deletes on remove. Deleting a
        // trainable slot's rows here is safe, for these reasons:
        //   - `deleteVectors(keys:)` matches (item_id, vector_index, model_id) with no
        //     generation clause, so the serving, pending-reclaim and building-shadow rows
        //     at each key all go. It reads and writes no `vector_generations` state, so the
        //     registry that reindex and reclaim consult is left as it was.
        //   - It runs before reindex's B-30 Find step (`ownedBuildingShadows()`). A shadow
        //     that reindex resumes is emptied by `replaceModelVectors(modelID:, [])` anyway,
        //     so ownership is unchanged and, once emptied, the shadow is as it would be.
        //   - Reclaim (`_reclaimModel`) picks its rows by predicate and is idempotent, so a
        //     pass that finds the removed rows already gone deletes nothing extra.
        //   - Publish rebuilds its resident structures from the serving generation. The
        //     `.vec` sidecar is trusted only when its generation stamp and live count match
        //     the serving-generation rows (`_ensureIndexBuilt`), so a sidecar written before
        //     this delete is rejected and rebuilt from the table.
        // One claims read serves the skipped families and the tombstones' retained-rows
        // flag, so a claim released mid-rebuild cannot make them disagree.
        let shared = try await sharedRepresentationFamilies()
        let removedVectorKeys = derivedVectorKeys(unitKeys: removedUnitKeys, shared: shared)
        try await vectorStore.deleteVectors(keys: removedVectorKeys)
        for id in removedIDs {
            try await tombstoneDerivedState(
                for: id, now: now, sharedRowsRetained: !shared.isEmpty)
        }
        // Clear persisted derived state so stale entries from removed drawers
        // cannot survive the rebuild. Bases before counts, as every other teardown
        // here does: a failure between the two deletes must never leave a basis
        // without its counts.
        try await invertedIndex.deleteAll()
        try await basisStore.deleteAll()
        try await countsStore.deleteAll()
        // Reset in-memory accumulators to factory state so trainTrainableSlots
        // starts fresh without stale counts folded in.
        for index in slots.indices {
            guard let factoryBlob = slots[index].freshBasisBlob,
                  let trainable = slots[index].provider as? any TrainableEmbeddingBasis,
                  let accumulator = try trainable.reconstructBasis(from: factoryBlob)
                    as? any TrainableEmbeddingBasis else {
                slots[index].countsAccumulator = nil
                slots[index].countsDocumentCount = 0
                continue
            }
            slots[index].countsAccumulator = accumulator
            slots[index].countsDocumentCount = 0
        }
        countsReloadRequired = false
        // Retrain and re-embed all surviving content from scratch.
        try await reindex(now: now)
        return CorpusPhysicalRemovalRebuildSummary(
            activeChunkCount: activeIDs.count,
            indexedChunkCount: activeIDs.count)
    }
}

// CorpusContentEngine+DerivedState.swift
// Deleting, clearing and tombstoning the derived rows of content.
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
    /// Delete the BM25 postings and vector rows for the given unit keys —
    /// exact-key scoped, never model-wide, and claim-aware: the families in
    /// `shared` keep their rows (see `derivedVectorKeys(unitKeys:shared:)`).
    func deleteDerivedRows(unitKeys: Set<String>, shared: Set<String>) async throws {
        let ordered = unitKeys.sorted()
        let vectorKeys = derivedVectorKeys(unitKeys: ordered, shared: shared)
        for key in ordered {
            try await invertedIndex.remove(itemID: key)
        }
        try await vectorStore.deleteVectors(keys: vectorKeys)
    }

    /// The vector keys of `unitKeys` in every claimed lane of every slot, trainable
    /// and stateless alike. CLAIM-AWARE: a key whose (model, lane) representation
    /// family is in `shared` (the caller's `sharedRepresentationFamilies()` read) is
    /// left out — the row may serve another claimant's exact representation. The
    /// engine only names what it exclusively owns; shared families outlive any
    /// single consumer's remove, destroy or physical-removal rebuild. Callers pass
    /// one read to every decision that depends on it, so a claim released mid-call
    /// cannot make the deletes and the tombstone flag disagree.
    func derivedVectorKeys(unitKeys: [String], shared: Set<String>) -> [VectorExactKey] {
        var vectorKeys: [VectorExactKey] = []
        for key in unitKeys {
            for slot in slots {
                for lane: Int in Self.claimedLanes {
                    if shared.contains("\(slot.provider.modelID)|\(lane)") { continue }
                    vectorKeys.append(VectorExactKey(
                        itemID: key, vectorIndex: lane,
                        modelID: slot.provider.modelID))
                }
            }
        }
        return vectorKeys
    }

    /// Representation families (modelID|lane) this engine's slots write
    /// that at least one OTHER consumer also claims. Rows in these
    /// families are never deleted by the engine's remove, destroy or
    /// physical-removal rebuild paths.
    func sharedRepresentationFamilies() async throws -> Set<String> {
        var shared: Set<String> = []
        for slot in slots {
            for lane: Int in Self.claimedLanes {
                let claimants = try await claims.claimants(
                    key: VectorRepresentationKey(
                        modelID: slot.provider.modelID,
                        modelVersion: slot.provider.modelVersion,
                        vectorIndex: lane))
                if claimants.contains(where: { $0 != Self.claimsConsumer }) {
                    shared.insert("\(slot.provider.modelID)|\(lane)")
                }
            }
        }
        return shared
    }

    /// Clear EVERYTHING derived for `id` (the remove path): BM25, vectors,
    /// passage rows, the coverage rows, and the index-state tombstone. Vector rows in
    /// a family another consumer claims are left in place, and the tombstone records
    /// that (`sharedRowsRetained`) so the release sweep can delete them later.
    func clearDerivedState(id: CorpusContentID, now: Date) async throws {
        let keys = try await unitKeys(for: id)
        // One claims read decides both the row deletes and the tombstone flag. Two reads
        // could disagree when a claim is released between them: rows skipped with no
        // flag would never be swept.
        let shared = try await sharedRepresentationFamilies()
        try await deleteDerivedRows(unitKeys: keys, shared: shared)
        try await tombstoneDerivedState(for: id, now: now, sharedRowsRetained: !shared.isEmpty)
    }

    /// The non-vector, non-BM25 half of ending `id`'s derived state: its coverage
    /// rows and passage rows are deleted, and its corpus_index_state row is
    /// soft-deleted. Shared by the remove path and the physical-removal rebuild.
    /// `sharedRowsRetained` is true when the caller found a claimed family among this
    /// engine's slots, which records that a release-sweep delete may be owed (bit 16).
    func tombstoneDerivedState(
        for id: CorpusContentID, now: Date, sharedRowsRetained: Bool
    ) async throws {
        try await coverageStore.clear(contentID: id)
#if CORPUSKIT_STANDALONE_PASSAGES
        if case .tokenWindows = configuration.indexUnit {
            _ = try await storage.rowStore.delete(
                table: "corpus_passages",
                where: .eq(Column(table: "corpus_passages", name: "content_id"), .text(id)))
        }
#endif
        // Soft-delete: retain the row as a tombstone (removed=1) instead of
        // hard-deleting so the active-content filter (lexically_indexed=1 AND
        // removed=0) can exclude it. Re-ingest clears removed and re-indexes.
        try await indexState.softRemove(
            contentID: id, now: now, sharedRowsRetained: sharedRowsRetained)
    }

    /// The ids among `ids` that a removal tombstoned (removed bit set), read in one
    /// batched statement. The recall, keyword and float lanes drop these from their
    /// results. `package` so the float lane, which is built in CorpusKitWholeRecordDense,
    /// can reach it.
    package func removedAmong(_ ids: Set<CorpusContentID>) async throws -> Set<CorpusContentID> {
        try await indexState.removedContentIDs(among: ids)
    }
}

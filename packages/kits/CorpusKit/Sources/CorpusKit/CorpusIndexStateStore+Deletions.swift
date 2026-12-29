import Foundation
import PersistenceKit

extension CorpusIndexStateStore {

    // MARK: - Deletions (hard expunge only — normal remove path is softRemove)

    /// Hard-delete one content ID's checkpoint (expunge path only).
    /// The standard remove path is `softRemove(contentID:now:)`.
    public func clear(contentID: CorpusContentID) async throws {
        try await clear(contentID: contentID, into: storage.rowStore)
    }

    /// Hard-delete one checkpoint through the caller's row store.
    func clear(contentID: CorpusContentID, into rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(
            table: "corpus_index_state",
            where: .eq(Column(table: "corpus_index_state", name: "content_id"), .text(contentID)))
    }

    /// Hard-delete every checkpoint (index rebuild from scratch).
    public func clearAll() async throws {
        try await clearAll(into: storage.rowStore)
    }

    /// Hard-delete every checkpoint through the caller's row store.
    func clearAll(into rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(
            table: "corpus_index_state", where: .isTrue)
    }

    /// Hard-delete every checkpoint except the tombstones that still owe a release-sweep
    /// delete (removed AND bit 16). Recall-index teardown uses this: a retained tombstone
    /// must outlive the teardown, because recall still has to filter its id while its
    /// shared rows wait for their last claim to be released.
    public func clearAllExceptRetainedTombstones() async throws {
        try await clearAllExceptRetainedTombstones(into: storage.rowStore)
    }

    /// Delete checkpoints other than retained tombstones through the caller's row store.
    func clearAllExceptRetainedTombstones(into rowStore: any RowStore) async throws {
        let bitmap = Column(table: "corpus_index_state", name: "operational_bitmap")
        // NOT (removed AND bit 16) = (NOT removed) OR (NOT bit 16).
        _ = try await rowStore.delete(
            table: "corpus_index_state",
            where: .or([
                .bitmaskNone(bitmap, mask: indexBitRemoved),
                .bitmaskNone(bitmap, mask: indexBitSharedRowsRetained)
            ]))
    }
}

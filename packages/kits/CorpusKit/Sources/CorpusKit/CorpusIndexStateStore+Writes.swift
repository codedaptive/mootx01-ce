import Foundation
import PersistenceKit

extension CorpusIndexStateStore {

    // MARK: - Checkpoint writes

    /// Upsert the checkpoint for one content ID. Idempotent — writing the
    /// same (revision, digest, indexVersion) again is harmless.
    /// The engine supplies the complete `operationalBitmap` value;
    /// the store stores it verbatim.
    public func advance(_ state: CorpusIndexState) async throws {
        try await advance(state, into: storage.rowStore)
    }

    /// Transaction-scoped checkpoint write. Queue batches use this to commit
    /// maintained provider counts and every corresponding content/cursor
    /// checkpoint as one last-write transaction.
    public func advance(_ state: CorpusIndexState, into rowStore: any RowStore) async throws {
        _ = try await rowStore.upsert(
            table: "corpus_index_state",
            values: [
                "content_id": .text(state.contentID),
                "revision": .int(state.revision),
                "digest": .text(state.digest),
                "index_version": .int(state.indexVersion),
                "applied_cursor": state.appliedCursor.map { TypedValue.text($0) } ?? .null,
                "updated_at": .timestamp(state.updatedAt),
                "operational_bitmap": .bitmap(state.operationalBitmap)
            ],
            conflictColumns: ["content_id"])
    }

    // MARK: - Soft-remove path

    /// Soft-delete a content row: set `removed=1` and clear all other
    /// lifecycle/coverage bits. The row is RETAINED as a tombstone so
    /// the active-content filter (`isLexicallyIndexed && !isRemoved`)
    /// can distinguish removed from never-indexed rows. No-op when the
    /// row does not exist.
    ///
    /// `sharedRowsRetained` records that the removal found a representation family
    /// another consumer claims, so the tombstone may owe a release-sweep delete (bit 16).
    ///
    /// Call sites: `CorpusContentEngine.tombstoneDerivedState(for:now:sharedRowsRetained:)`,
    /// reached from the remove path and the physical-removal rebuild.
    public func softRemove(
        contentID: CorpusContentID, now: Date, sharedRowsRetained: Bool = false
    ) async throws {
        try await softRemove(
            contentID: contentID, now: now, sharedRowsRetained: sharedRowsRetained,
            into: storage.rowStore)
    }

    /// Read and tombstone one checkpoint on the caller's row store, preserving its cursor.
    func softRemove(
        contentID: CorpusContentID, now: Date, sharedRowsRetained: Bool,
        into rowStore: any RowStore
    ) async throws {
        guard let existing = try await state(for: contentID, from: rowStore) else { return }
        _ = try await rowStore.upsert(
            table: "corpus_index_state",
            values: [
                "content_id": .text(contentID),
                // Reset revision/digest so the idempotence gate fires on re-ingest.
                "revision": .int(0),
                "digest": .text(""),
                "index_version": .int(0),
                "applied_cursor": existing.appliedCursor.map { TypedValue.text($0) } ?? .null,
                "updated_at": .timestamp(now),
                // removed=1 (plus bit 16 when a shared family was skipped); all other
                // bits cleared (no lexical, no coverage, no generation).
                "operational_bitmap": .bitmap(softRemovedBitmap(sharedRowsRetained: sharedRowsRetained))
            ],
            conflictColumns: ["content_id"])
    }

    // MARK: - Bitmap update (coverage bits)

    /// Update only the `operational_bitmap` for an existing row.
    /// Used by coverage write paths to stamp coverage bits and
    /// generation without touching other checkpoint fields.
    /// No-op when the row does not exist.
    public func updateBitmap(contentID: CorpusContentID, bitmap: Int64) async throws {
        _ = try await storage.rowStore.update(
            table: "corpus_index_state",
            values: ["operational_bitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "corpus_index_state", name: "content_id"),
                       .text(contentID)))
    }

    /// Transaction-scoped bitmap update.
    public func updateBitmap(
        contentID: CorpusContentID, bitmap: Int64, into rowStore: any RowStore
    ) async throws {
        _ = try await rowStore.update(
            table: "corpus_index_state",
            values: ["operational_bitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "corpus_index_state", name: "content_id"),
                       .text(contentID)))
    }
}

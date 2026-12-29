// CorpusIndexStateStore.swift
//
// The revision/digest/cursor checkpoint lane.
//
// `corpus_index_state` records, per canonical content ID, which
// (revision, digest, indexVersion) the derived indexes currently reflect
// and the last applied source cursor. It carries NO text. It is derived,
// rebuildable state — present in BOTH schema profiles (standalone and
// attached), and the idempotence anchor of the indexing contract: an
// upsert is idempotent on (id, revision, digest, indexVersion); a worker
// that observes a mismatch between its job and the CURRENT record rejects
// the job WITHOUT advancing this checkpoint.

import Foundation
import PersistenceKit

/// Durable store over `corpus_index_state` and the `corpus_bitmap_generation`
/// singleton (the global basis-generation counter for coverage invalidation).
public actor CorpusIndexStateStore {

    internal let storage: any Storage

    public init(storage: any Storage) {
        self.storage = storage
    }

    // MARK: - Queries

    /// The checkpoint for one content ID, or nil when never indexed.
    public func state(for contentID: CorpusContentID) async throws -> CorpusIndexState? {
        try await state(for: contentID, from: storage.rowStore)
    }

    /// Read one checkpoint through the caller's row store and count its statement once.
    func state(for contentID: CorpusContentID, from rowStore: any RowStore) async throws -> CorpusIndexState? {
        stateReadStatementCount += 1
        let rows = try await rowStore.query(
            table: "corpus_index_state",
            where: .eq(Column(table: "corpus_index_state", name: "content_id"), .text(contentID)),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first else { return nil }
        return Self.decode(contentID: contentID, row: row)
    }

    /// The checkpoints of `contentIDs`, read by content ID: one indexed `IN`
    /// statement per `InList.chunkSize` ids, so a claimed batch costs one read
    /// instead of one per record. IDs with no checkpoint are absent from the
    /// result; each present entry equals what `state(for:)` returns for it.
    public func states(for contentIDs: [CorpusContentID]) async throws -> [CorpusContentID: CorpusIndexState] {
        try await states(for: contentIDs, from: storage.rowStore)
    }

    /// Read distinct checkpoints through the caller's row store, counting one statement per IN chunk.
    func states(
        for contentIDs: [CorpusContentID], from rowStore: any RowStore
    ) async throws -> [CorpusContentID: CorpusIndexState] {
        // `queryIn` needs distinct values (a value in two chunks would come
        // back twice).
        var seen = Set<CorpusContentID>()
        let values = contentIDs.filter { seen.insert($0).inserted }.map { TypedValue.text($0) }
        stateReadStatementCount += InList.chunks(values).count
        let rows = try await rowStore.queryIn(
            table: "corpus_index_state",
            column: Column(table: "corpus_index_state", name: "content_id"),
            values: values)
        var out: [CorpusContentID: CorpusIndexState] = [:]
        out.reserveCapacity(rows.count)
        for row in rows {
            guard case let .text(contentID)? = row["content_id"],
                  let state = Self.decode(contentID: contentID, row: row) else { continue }
            out[contentID] = state
        }
        return out
    }

    /// Checkpoint-read statements this store has issued by `state(for:)` and
    /// `states(for:)`. A test seam: a drained batch must cost one batched read
    /// per chunk of `InList.chunkSize` ids, not one statement per record.
    public private(set) var stateReadStatementCount = 0

    /// Every checkpointed state row, ascending by content ID.
    /// The reconciliation set migration verification compares against the canonical ID set.
    public func allStates() async throws -> [CorpusIndexState] {
        try await allStates(from: storage.rowStore)
    }

    /// Read every checkpoint through the caller's row store, sorted by content ID.
    func allStates(from rowStore: any RowStore) async throws -> [CorpusIndexState] {
        let rows = try await rowStore.query(
            table: "corpus_index_state", where: nil, orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row -> CorpusIndexState? in
            guard case let .text(contentID)? = row["content_id"] else { return nil }
            return Self.decode(contentID: contentID, row: row)
        }.sorted { $0.contentID < $1.contentID }
    }

    // MARK: - Decoding

    private static func decode(contentID: String, row: StorageRow) -> CorpusIndexState? {
        guard case let .int(revision)? = row["revision"],
              case let .text(digest)? = row["digest"],
              case let .int(indexVersion)? = row["index_version"] else { return nil }
        let appliedCursor: String?
        if case let .text(cursor)? = row["applied_cursor"] {
            appliedCursor = cursor
        } else {
            appliedCursor = nil
        }
        guard let updatedAt = decodeDate(row["updated_at"]) else { return nil }
        // operational_bitmap: decode the bitmap column; tolerate absence for
        // rows migrated before the DEFAULT is applied in InMemory backends
        // (SQLite always provides the column DEFAULT after migration).
        let operationalBitmap: Int64
        switch row["operational_bitmap"] {
        case let .bitmap(bm)?:
            operationalBitmap = bm
        case let .int(bm)?:
            // Defensive: InMemory test backends may surface the column as .int
            // when DEFAULT 0 was applied via the schema migration path.
            operationalBitmap = bm
        default:
            operationalBitmap = 0
        }
        return CorpusIndexState(
            contentID: contentID, revision: revision, digest: digest,
            indexVersion: indexVersion, appliedCursor: appliedCursor, updatedAt: updatedAt,
            operationalBitmap: operationalBitmap)
    }

    /// Decode a TIMESTAMP column tolerant of `.timestamp` (InMemory) and
    /// `.text` ISO8601 (SQLite, where TIMESTAMP is physically TEXT) — the
    /// same primitive-tolerance discipline used in `BasisStore.decodeDate`.
    private static func decodeDate(_ value: TypedValue?) -> Date? {
        switch value ?? .null {
        case let .timestamp(d):
            return d
        case let .text(s):
            let fractional = ISO8601DateFormatter()
            fractional.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
            if let d = fractional.date(from: s) { return d }
            let plain = ISO8601DateFormatter()
            plain.formatOptions = [.withInternetDateTime]
            return plain.date(from: s)
        default:
            return nil
        }
    }
}

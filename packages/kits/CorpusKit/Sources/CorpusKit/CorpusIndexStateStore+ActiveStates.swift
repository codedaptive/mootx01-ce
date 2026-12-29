import Foundation
import PersistenceKit

extension CorpusIndexStateStore {

    /// Every state row where `isLexicallyIndexed == true` and
    /// `isRemoved == false`, excluding the feedCursorRowID sentinel.
    /// This is the active-content set used by backfill and batch-train paths.
    public func activeIndexedStates() async throws -> [CorpusIndexState] {
        try await activeIndexedStates(from: storage.rowStore)
    }

    /// Read lexically indexed, nonremoved checkpoints through the caller's row store.
    func activeIndexedStates(from rowStore: any RowStore) async throws -> [CorpusIndexState] {
        try await allStates(from: rowStore).filter {
            $0.isLexicallyIndexed && !$0.isRemoved
        }
    }

    /// The subset of `candidates` whose state row is lexically indexed and not
    /// removed: the same membership test as `activeIndexedStates()`, read by
    /// content ID instead of over the whole table. One indexed `IN` statement
    /// per `InList.chunkSize` candidates, so the cost is the size of
    /// `candidates` and not the size of the index. The feed-cursor sentinel is
    /// never active (zero bitmap), so it cannot appear even if named.
    public func activeIndexedContentIDs(among candidates: Set<CorpusContentID>) async throws -> Set<CorpusContentID> {
        try await activeIndexedContentIDs(among: candidates, from: storage.rowStore)
    }

    /// Read the active subset of the candidates through the caller's row store.
    func activeIndexedContentIDs(
        among candidates: Set<CorpusContentID>, from rowStore: any RowStore
    ) async throws -> Set<CorpusContentID> {
        let bitmap = Column(table: "corpus_index_state", name: "operational_bitmap")
        let rows = try await rowStore.queryIn(
            table: "corpus_index_state",
            column: Column(table: "corpus_index_state", name: "content_id"),
            values: candidates.map { TypedValue.text($0) },
            extra: .and([
                .bitmaskAll(bitmap, mask: indexBitLexicallyIndexed),
                .bitmaskNone(bitmap, mask: indexBitRemoved)
            ]),
            columns: ["content_id"])
        var active = Set<CorpusContentID>()
        for row in rows {
            if case let .text(contentID)? = row["content_id"] { active.insert(contentID) }
        }
        return active
    }

    /// The number of state rows where `isLexicallyIndexed == true` and
    /// `isRemoved == false` (the feedCursorRowID sentinel carries a zero bitmap
    /// and is excluded), as one `SELECT COUNT(*)` — no row is read or decoded.
    /// Equal to `activeIndexedStates().count`.
    public func activeIndexedCount() async throws -> Int {
        try await activeIndexedCount(from: storage.rowStore)
    }

    /// Count lexically indexed, nonremoved rows with one count on the caller's row store.
    func activeIndexedCount(from rowStore: any RowStore) async throws -> Int {
        let bitmap = Column(table: "corpus_index_state", name: "operational_bitmap")
        return try await rowStore.count(
            table: "corpus_index_state",
            where: .and([
                .bitmaskAll(bitmap, mask: indexBitLexicallyIndexed),
                .bitmaskNone(bitmap, mask: indexBitRemoved)
            ]))
    }

    /// The subset of `candidates` whose state row is tombstoned (`isRemoved`).
    /// A candidate with no state row is not removed, and an empty `candidates`
    /// reads nothing. One indexed `IN` statement per `InList.chunkSize` candidates,
    /// the same shape as `activeIndexedContentIDs(among:)`. Recall calls it once per
    /// lane pass to keep tombstoned content out of the results.
    public func removedContentIDs(among candidates: Set<CorpusContentID>) async throws -> Set<CorpusContentID> {
        try await removedContentIDs(among: candidates, from: storage.rowStore)
    }

    /// Read removed candidates through the caller's row store; empty input reads nothing.
    func removedContentIDs(
        among candidates: Set<CorpusContentID>, from rowStore: any RowStore
    ) async throws -> Set<CorpusContentID> {
        guard !candidates.isEmpty else { return [] }
        let bitmap = Column(table: "corpus_index_state", name: "operational_bitmap")
        let rows = try await rowStore.queryIn(
            table: "corpus_index_state",
            column: Column(table: "corpus_index_state", name: "content_id"),
            values: candidates.map { TypedValue.text($0) },
            extra: .bitmaskAll(bitmap, mask: indexBitRemoved),
            columns: ["content_id"])
        var removed = Set<CorpusContentID>()
        for row in rows {
            if case let .text(contentID)? = row["content_id"] { removed.insert(contentID) }
        }
        return removed
    }
}

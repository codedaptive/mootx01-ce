import Foundation
import PersistenceKit

extension CorpusIndexStateStore {

    /// The tombstones whose vector rows were left in a claimed family (removed AND
    /// bit 16), ascending by content ID. The release sweep reads this once per reconcile;
    /// an empty result costs that one read and nothing else.
    public func sharedRowsRetainedContentIDs() async throws -> [CorpusContentID] {
        try await sharedRowsRetainedContentIDs(from: storage.rowStore)
    }

    /// Read retained tombstone IDs through the caller's row store, sorted by content ID.
    func sharedRowsRetainedContentIDs(from rowStore: any RowStore) async throws -> [CorpusContentID] {
        let rows = try await rowStore.query(
            table: "corpus_index_state",
            where: Self.sharedRowsRetainedPredicate,
            orderBy: [], limit: nil, offset: nil,
            columns: ["content_id"])
        var ids: [CorpusContentID] = []
        for row in rows {
            if case let .text(contentID)? = row["content_id"] { ids.append(contentID) }
        }
        return ids.sorted()
    }

    /// Clear bit 16 on named rows, preserving all other bits. Non-empty input
    /// runs the read-modify-write in one serializable transaction: a re-ingest that
    /// overwrites the bitmap between a read and a write would otherwise have its
    /// cleared state resurrected as a removed row. Named IDs without bit 16 are
    /// left as they are.
    public func clearSharedRowsRetained(contentIDs: [CorpusContentID]) async throws {
        let distinct = Array(Set(contentIDs))
        guard !distinct.isEmpty else { return }
        try await storage.transaction(isolation: .serializable) { txn in
            try await self.clearSharedRowsRetained(contentIDs: distinct, into: txn.rowStore)
        }
    }

    /// Clear only bit 16 on distinct named rows using the caller's row store, without opening a transaction.
    func clearSharedRowsRetained(contentIDs: [CorpusContentID], into rowStore: any RowStore) async throws {
        let distinct = Array(Set(contentIDs))
        guard !distinct.isEmpty else { return }
        let bitmap = Column(table: "corpus_index_state", name: "operational_bitmap")
        let contentColumn = Column(table: "corpus_index_state", name: "content_id")
        let rows = try await rowStore.queryIn(
            table: "corpus_index_state",
            column: contentColumn,
            values: distinct.map { TypedValue.text($0) },
            extra: .bitmaskAll(bitmap, mask: indexBitSharedRowsRetained),
            columns: ["content_id", "operational_bitmap"])
        for row in rows {
            guard case let .text(contentID)? = row["content_id"] else { continue }
            let current: Int64
            switch row["operational_bitmap"] {
            case let .bitmap(value)?: current = value
            case let .int(value)?: current = value
            default: continue
            }
            _ = try await rowStore.update(
                table: "corpus_index_state",
                values: ["operational_bitmap": .bitmap(current & ~indexBitSharedRowsRetained)],
                where: .eq(contentColumn, .text(contentID)))
        }
    }
}

import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    // MARK: - Hard-delete erasure

    /// Scrub chunks of `sourceID` stamped at or before `stamp` in full
    /// (physical_time, logical_count, node_id) order. Later chunks keep their
    /// text. An unreadable stamp counts as covered: erasure wins when coverage
    /// cannot be decided.
    ///
    /// Keep each covered row but set `text` to "" and `content_hash` to NULL:
    /// a raw hash would confirm a guess of the destroyed text. Recompute the
    /// source's Merkle root, which is NULL for a fully scrubbed source.
    ///
    /// Runs on the storage's own row store; Rust twin `scrub_covered`.
    ///
    /// - Returns: the number of chunk rows the update matched.
    @discardableResult
    public func scrubText(sourceID: String, coveredBy stamp: HLC) async throws -> Int {
        try await Self.scrubCovered(sourceID: sourceID, coveredBy: stamp, rows: storage.rowStore)
    }

    /// The bounded scrub as part of a caller's transaction: `rowStore` is the
    /// block's row store. `Corpus.expunge(sourceID:now:)` uses it.
    @discardableResult
    func scrubText(sourceID: String, coveredBy stamp: HLC, in rowStore: any RowStore) async throws -> Int {
        try await Self.scrubCovered(sourceID: sourceID, coveredBy: stamp, rows: rowStore)
    }

    /// Apply the same coverage rule on the row store supplied by the bounded
    /// scrub, expunge, ingest or inbound sync.
    ///
    /// Coverage is decided in Swift, not in a SQL predicate: a column compare
    /// cannot see a stamp it cannot read (SQLite keeps non-numeric text in an
    /// INT column and orders it after every integer, and a logical count past
    /// Int32 compares as a large number), and such a chunk must count as
    /// covered. The source's rows are read with their key and stamp columns,
    /// `CorpusErasureStore.fullWidthStamp` decides each (nil is covered), and
    /// the covered rows are updated by their keys as read, at most
    /// `InList.chunkSize` per statement. A key reads back typed and binds as
    /// the one encoding every chunk writer stores (local inserts and the
    /// inbound seam write the typed UUID), so each update matches the row it
    /// was read from. Rust `scrub_source_in` decides coverage the same way.
    static func scrubCovered(sourceID: String, coveredBy stamp: HLC, rows: any RowStore) async throws -> Int {
        let held = try await rows.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil,
            columns: ["id", "physical_time", "logical_count", "node_id"])
        let covered: [TypedValue] = held.compactMap { row in
            guard let id = row["id"],
                  CorpusErasureStore.fullWidthStamp(row.values).map({ $0 <= stamp }) ?? true
            else { return nil }
            return id
        }
        var scrubbed = 0
        var start = 0
        while start < covered.count {
            let part = covered[start..<min(start + InList.chunkSize, covered.count)]
            scrubbed += try await rows.update(
                table: "chunks",
                values: scrubbedColumns,
                where: .in(Column(table: "chunks", name: "id"), Array(part)))
            start += InList.chunkSize
        }
        try await rollupCorpusMerkleRoot(sourceID: sourceID, rows: rows)
        return scrubbed
    }

    /// The column values a scrub writes: empty text, NULL content hash.
    private static let scrubbedColumns: [String: TypedValue] = ["text": .text(""), "content_hash": .null]
}

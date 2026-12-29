// Past 150 lines: the delivery, raw reads and shared scenario steps for CorpusErasureSyncTests's tests; one file keeps the helpers its tests share.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureSyncTests {
    // MARK: - Delivery (the composer)

    /// The sync-tagged write an engine uses for an inbound row.
    enum CorpusErasureDelivery: String, Sendable, CaseIterable, CustomTestStringConvertible {
        case upsert
        case insert
        var testDescription: String { rawValue }
    }

    /// Deliver one inbound row to `storage` through the CorpusKit inbound seam.
    func deliver(
        _ table: String,
        _ values: [String: TypedValue],
        to storage: any Storage,
        via delivery: CorpusErasureDelivery = .upsert
    ) async throws {
        let seam = CorpusKitSync.inboundStorage(wrapping: storage)
        switch delivery {
        case .upsert:
            _ = try await seam.rowStore.upsertSync(
                table: table, values: values, conflictColumns: ["id"])
        case .insert:
            _ = try await seam.rowStore.insertSync(table: table, values: values)
        }
    }

    /// Deliver a row whose id the receiver already holds. Write-once makes the
    /// write a no-op that returns normally, through `insertSync` and `upsertSync`
    /// alike (CORPUSKIT_SPEC § 13.4). Any throw, `duplicateKey` included, fails
    /// the calling test, so the backend's own primary-key refusal of a duplicate
    /// insert cannot stand in for write-once.
    func redeliver(
        _ table: String,
        _ values: [String: TypedValue],
        to storage: any Storage,
        via delivery: CorpusErasureDelivery
    ) async throws {
        let error = await thrownError {
            try await deliver(table, values, to: storage, via: delivery)
        }
        try #require(error == nil,
                     "a held \(table) key redelivered via \(delivery) returns normally, got \(String(describing: error))")
    }

    /// Ship a sender's local scrub: one `{id}`-only upsert per scrubbed chunk.
    func deliverScrubs(of rows: [StorageRow], to storage: any Storage) async throws {
        for row in rows {
            let id = try #require(row["id"])
            try await deliver("chunks", ["id": id], to: storage)
        }
    }

    /// Ship a sender's chunk rows as read (full values).
    func deliverChunks(
        _ rows: [StorageRow], to storage: any Storage, via delivery: CorpusErasureDelivery = .upsert
    ) async throws {
        for row in rows {
            try await deliver("chunks", row.values, to: storage, via: delivery)
        }
    }

    /// A C-origin chunk row for `source`, stamped `stamp` (full-width columns and
    /// a packed `hlc` made from the same stamp), with a fixed 32-byte content hash.
    func foreignChunk(
        id: UUID, source: String, text: String, stamp: HLC
    ) -> [String: TypedValue] {
        [
            "id": .uuid(id),
            "source_id": .text(source),
            "start_offset": .int(0),
            "length": .int(Int64(text.count)),
            "text": .text(text),
            "hlc": .hlc(stamp),
            "physical_time": .int(stamp.physicalTime),
            "logical_count": .int(Int64(stamp.logicalCount)),
            "node_id": .int(Int64(stamp.nodeID)),
            "metadata": .json(Data("{}".utf8)),
            "created_at": .timestamp(Self.tForeign),
            "content_hash": .blob(Self.foreignHash)
        ]
    }

    /// The content hash every C-origin row ships with ("as received" check).
    static let foreignHash = Data(repeating: 0xC3, count: 32)

    /// An erasure row as a sender ships it: key, source and full-width stamp.
    static func erasureRow(source: String, stamp: HLC) -> [String: TypedValue] {
        [
            "id": .uuid(CorpusErasureStore.erasureUUID(for: source, stamp: stamp)),
            "source_id": .text(source),
            "physical_time": .int(stamp.physicalTime),
            "logical_count": .int(Int64(stamp.logicalCount)),
            "node_id": .int(Int64(stamp.nodeID))
        ]
    }

    // MARK: - Raw reads

    func chunkRows(_ storage: any Storage, source: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    func chunkRow(_ storage: any Storage, id: UUID) async throws -> StorageRow? {
        let rows = try await storage.rowStore.query(
            table: "chunks", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        return rows.first { rowUUID($0["id"]) == id }
    }

    func erasureRows(_ storage: any Storage) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "corpus_erasures", where: .isTrue, orderBy: [], limit: nil, offset: nil)
    }

    /// The raw `corpus_metadata.merkle_root` for `source`: nil when no row exists.
    func merkleRootColumn(_ storage: any Storage, source: String) async throws -> TypedValue? {
        let rows = try await storage.rowStore.query(
            table: "corpus_metadata",
            where: .eq(Column(table: "corpus_metadata", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
        guard let row = rows.first else { return nil }
        return row["merkle_root"] ?? .null
    }

    /// The erasure stamp B holds for `source`, through the store's public read.
    func heldErasureStamp(_ storage: any Storage, source: String) async throws -> HLC? {
        try await CorpusErasureStore(storage: storage).erasureStamp(sourceID: source)
    }

    /// A UUID column: `.uuid` where the backend keeps it, `.text` on SQLite.
    func rowUUID(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id): return id
        case .text(let text): return UUID(uuidString: text)
        default: return nil
        }
    }

    /// The full-width stamp of a chunk or erasure row.
    func stamp(of row: StorageRow) -> HLC? {
        guard case let .int(physical) = row["physical_time"] ?? .null,
              case let .int(logical) = row["logical_count"] ?? .null,
              case let .int(node) = row["node_id"] ?? .null,
              let logical32 = Int32(exactly: logical),
              let node32 = Int32(exactly: node) else { return nil }
        return HLC(physicalTime: physical, logicalCount: logical32, nodeID: node32)
    }

    /// The error `body` throws, or nil when it returns normally.
    func thrownError(_ body: () async throws -> Void) async -> (any Error)? {
        do {
            try await body()
            return nil
        } catch {
            return error
        }
    }

    func isNull(_ value: TypedValue?) -> Bool {
        value == nil || value == .null
    }

    /// Scrubbed by the S-218 rule: empty text and a NULL content hash.
    func isScrubbed(_ row: StorageRow) -> Bool {
        row["text"] == .text("") && isNull(row["content_hash"])
    }

    /// A fully erased source's root: the column is NULL (an absent row also
    /// reports no root).
    func rootIsNull(_ storage: any Storage, source: String) async throws -> Bool {
        isNull(try await merkleRootColumn(storage, source: source))
    }

    /// `removed_sources.removed_at` for `source`, decoded from the timestamp
    /// column (`.timestamp` when declared, ISO8601 `.text` otherwise).
    func removedAt(_ storage: any Storage, source: String) async throws -> Date? {
        let rows = try await storage.rowStore.query(
            table: "removed_sources",
            where: .eq(Column(table: "removed_sources", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
        switch rows.first?["removed_at"] ?? .null {
        case .timestamp(let date): return date
        case .text(let text): return ISO8601DateFormatter().date(from: text)
        default: return nil
        }
    }

    // MARK: - Shared scenario steps

    /// A ingests S at `tIngest` and returns S's chunk rows as read before any
    /// expunge (what an engine has already shipped).
    func ingestS(on device: Device, text: String = textS, now: Date = tIngest)
        async throws -> [StorageRow]
    {
        try await device.corpus.ingest(text, sourceID: sourceS, now: now)
        let rows = try await chunkRows(device.storage, source: sourceS)
        try #require(!rows.isEmpty, "ingest of S wrote no chunk rows")
        for row in rows {
            try #require(row["text"] != .text(""), "a freshly ingested chunk must carry text")
        }
        return rows
    }

    /// A expunges S at `now` and returns its single erasure row.
    func expungeS(on device: Device, now: Date) async throws -> StorageRow {
        try await device.corpus.expunge(sourceID: sourceS, now: now)
        let rows = try await erasureRows(device.storage)
        try #require(rows.count == 1, "expunge must leave exactly one erasure row, found \(rows.count)")
        return rows[0]
    }

    /// B holds S's erasure as A shipped it; returns B's stored stamp E.
    func receiverHoldingErasure() async throws -> (b: Device, e: HLC) {
        let a = try await makeDevice("A", prefix: "corpus-erasure-")
        let b = try await makeDevice("B", prefix: "corpus-erasure-")
        _ = try await ingestS(on: a)
        let erasure = try await expungeS(on: a, now: tExpunge)
        try await deliver("corpus_erasures", erasure.values, to: b.storage)
        let e = try #require(try await heldErasureStamp(b.storage, source: sourceS),
                             "B must hold S's erasure after delivery")
        return (b, e)
    }
}

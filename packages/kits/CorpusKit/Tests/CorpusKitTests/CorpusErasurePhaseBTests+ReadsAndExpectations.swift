// Past 150 lines: the raw reads and expectations for CorpusErasurePhaseBTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    // MARK: - Raw reads

    func chunkRows(_ storage: any Storage, source: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    func erasureRows(_ storage: any Storage) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
    }

    func uuidValue(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id)?: return id
        case .text(let text)?: return UUID(uuidString: text)
        default: return nil
        }
    }

    func uuidSet(_ rows: [StorageRow]) -> Set<UUID> {
        Set(rows.compactMap { uuidValue($0["id"]) })
    }

    /// The `text` column of a chunk row.
    func rowText(_ row: StorageRow) -> String? {
        if case let .text(text)? = row["text"] { return text }
        return nil
    }

    /// A chunk row whose text the erasure has cleared.
    func isScrubbed(_ row: StorageRow) -> Bool {
        rowText(row) == ""
    }

    /// The full-width stamp of an erasure row, or nil when a column is unreadable.
    func storedStamp(_ row: StorageRow) -> HLC? {
        guard case let .int(physical)? = row["physical_time"],
              case let .int(logical)? = row["logical_count"],
              case let .int(node)? = row["node_id"],
              let logical32 = Int32(exactly: logical),
              let node32 = Int32(exactly: node) else { return nil }
        return HLC(physicalTime: physical, logicalCount: logical32, nodeID: node32)
    }

    /// The recall probe the gates use: a wide limit, so no covered hit hides
    /// behind the cut.
    func recallHits(_ corpus: Corpus, _ query: String) async throws -> [ScoredChunk] {
        try await corpus.recall(query, limit: 20, now: tReingest)
    }

    /// The sources of the keyword hits for `query`, limit 20.
    func keywordSources(_ corpus: Corpus, _ query: String) async throws -> [String] {
        try await corpus.bm25TopKBySource(query: query, limit: 20).map { $0.sourceID }
    }

    /// The re-add contract (S-249): the text re-added after an erasure is held under
    /// new ids and carries its text, and the erased rows stay scrubbed.
    func expectReAddTakesNewIdentity(_ device: Device, text: String, oldIDs: Set<UUID>) async throws {
        try await expectReAddTakesNewIdentity(storage: device.storage, text: text, oldIDs: oldIDs)
    }

    /// The same contract over a bare storage, for the import routes that hold no `Device`.
    func expectReAddTakesNewIdentity(storage: any Storage, text: String, oldIDs: Set<UUID>) async throws {
        let rows = try await chunkRows(storage, source: sourceS)
        let fresh = rows.filter { rowText($0) == text }
        #expect(!fresh.isEmpty, "the re-added text has no chunk row that carries its text")
        #expect(uuidSet(fresh).isDisjoint(with: oldIDs), "the re-added text reused an erased chunk id")
        for row in rows {
            guard let id = uuidValue(row["id"]), oldIDs.contains(id) else { continue }
            #expect(isScrubbed(row), "an erased chunk row was overwritten by the re-add")
        }
    }

    /// The import route contract (S-249) through one batch route, `importBatch`: the
    /// serial or sharded `ingestBatchImport`, or the legacy queue import. Identical
    /// text is re-added after an erasure and takes a new identity. A duplicate of
    /// that re-add in the same incarnation inserts nothing, which the canonical count,
    /// the BM25 score and the recall hit count show without a raw row count.
    func expectImportRouteReAddTakesNewIdentity(
        _ corpus: Corpus,
        _ storage: any Storage,
        importBatch: ([(text: String, sourceID: String, now: Date)]) async throws -> Void
    ) async throws {
        try await importBatch([(text: textS, sourceID: sourceS, now: tIngest)])
        let oldIDs = uuidSet(try await chunkRows(storage, source: sourceS))
        try #require(!oldIDs.isEmpty, "the import wrote no chunk rows")

        try await corpus.expunge(sourceID: sourceS, now: tExpunge)
        try await importBatch([(text: textS, sourceID: sourceS, now: tReingest)])
        try await expectReAddTakesNewIdentity(storage: storage, text: textS, oldIDs: oldIDs)

        let countAfterReAdd = try await corpus.count()
        let scoreAfterReAdd = try await corpus.bm25TopKBySource(query: "glaciers", limit: 20)
            .first { $0.sourceID == sourceS }?.score
        let hitsAfterReAdd = try await recallHits(corpus, "glaciers").count
        try #require(scoreAfterReAdd != nil, "precondition: the re-added text is keyword-ranked")

        try await importBatch([(text: textS, sourceID: sourceS, now: tReingest)])
        #expect(try await corpus.count() == countAfterReAdd,
                "a duplicate import in the same incarnation changed the canonical count")
        let scoreAfterDuplicate = try await corpus.bm25TopKBySource(query: "glaciers", limit: 20)
            .first { $0.sourceID == sourceS }?.score
        #expect(scoreAfterDuplicate == scoreAfterReAdd,
                "a duplicate import in the same incarnation changed the BM25 score")
        #expect(try await recallHits(corpus, "glaciers").count == hitsAfterReAdd,
                "a duplicate import in the same incarnation changed the recall hit count")
    }

    /// The BM25 score of `sourceID` for `query` in the top 20, or nil when it is not ranked.
    func keywordScore(_ corpus: Corpus, _ query: String, sourceID: String) async throws -> Float? {
        try await corpus.bm25TopKBySource(query: query, limit: 20).first { $0.sourceID == sourceID }?.score
    }

    /// The rows of `table` whose `item_id` is `itemID`, as stored: a raw read with no generation filter.
    func rowsForItem(_ storage: any Storage, table: String, itemID: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: table, where: .eq(Column(table: table, name: "item_id"), .text(itemID)),
            orderBy: [], limit: nil, offset: nil)
    }

    /// Seeds the live chunk clock with a filler, records the local expunge frontier for
    /// S through the public store (which raises no clock), runs `allocate`, then checks
    /// the one S chunk it wrote: the id that names the frontier, and a stamp above it.
    @discardableResult
    func allocateAboveHeldFrontier(
        storage: any Storage, corpus: Corpus, allocate: () async throws -> Void
    ) async throws -> HLC {
        let golden = try chunkVector("c10_transport_text_frontier")
        try #require(golden.text == textS, "fixture c10 is not the text the gate ingests")
        try await corpus.ingest(textT, sourceID: Self.sourceSeed, now: tIngest)
        try await CorpusErasureStore(storage: storage).recordErasure(sourceID: sourceS, stamp: Self.localExpungeFrontier)

        try await allocate()

        let rows = try await chunkRows(storage, source: sourceS).filter { rowText($0) == textS }
        try #require(rows.count == 1, "expected one S chunk carrying the text, found \(rows.count)")
        #expect(uuidSet(rows) == [golden.expectedUuid], "the chunk id does not name the held frontier")
        let stamp = try #require(storedStamp(rows[0]))
        #expect(stamp > Self.localExpungeFrontier, "the allocation stamp is not above the held frontier")
        return stamp
    }

    /// Mounts the ingest queue, runs `body`, and drops the queue with its drain workers
    /// joined. The drop is awaited on success and on any throw, so a failed assertion or
    /// a required value that is missing still stops the background workers.
    func withMountedQueue(_ corpus: Corpus, _ body: () async throws -> Void) async throws {
        do {
            try await corpus.mountIngestQueue()
            try await body()
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }
}

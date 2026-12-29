// RecordFiledDateTests: drain tests. The suite and its traits are declared in RecordFiledDateTests.swift.
// Past 150 lines: the drain cases G6, G6 (counts) and G7, each a full drain whose filed dates and write instant are read back through SQLite.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit

extension RecordFiledDateTests {
    /// G6. Two guarantees about one batched drain, kept apart:
    ///
    /// - Vector filing (S-202): each record is captured at its own old date and
    ///   enqueued at the much later write instant. Every vector row the drain
    ///   writes is filed at its own record's capture date, never at the batch
    ///   instant.
    /// - Metadata parity pin: the drain's first batch trains the untrained basis
    ///   at the batch's own instant, and the counts row it writes carries that
    ///   instant as `updated_at`. The Swift drain already did this; the Rust port
    ///   must match it.
    @Test("G6: a drain files vectors at each record's date; its counts row carries the batch write instant")
    func g6DrainFilesRecordDatesAndStampsCountsAtWriteInstant() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try Self.holdEncodeLease(in: TestScratch.directory)
        defer { lease.release() }
        let engine = try await CorpusContentEngine(
            standaloneOn: storage,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        let documents = CorpusDocumentStore(storage: storage)
        let texts = ["one harbour", "two ferry"]
        // Each record's capture date is distinct, and both are far before the write instant.
        let captured = texts.indices.map { FiledInstant.fileMillis + Int64($0) * 1_000 }
        for (index, text) in texts.enumerated() {
            try await documents.put(text, id: "g6-\(index)", now: FiledInstant.date(captured[index]))
        }

        let items: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] =
            texts.enumerated().map { item in
                (change: CorpusContentChange.upsert(
                    id: "g6-\(item.offset)", revision: 1,
                    digest: CorpusContentDigest.digest(item.element)),
                 cursor: nil, writeInstant: FiledInstant.write)
            }
        try await engine.enqueueChangeBatch(items)

        #expect(try await engine.drainContentQueueOnce() == 2)

        // Vector filing: each drained record's rows carry its own capture date.
        for (index, filed) in captured.enumerated() {
            let rows = try await Self.filedVectorRows(storage, itemID: "g6-\(index)")
            try #require(!rows.isEmpty, "the drain wrote no vector rows for g6-\(index)")
            let wrong = Self.misfiled(rows, expected: filed)
            #expect(wrong.isEmpty,
                    "\(wrong.count) of \(rows.count) drained rows for g6-\(index) are not filed at its capture date \(filed): \(wrong)")
        }

        // Metadata parity pin: the counts row carries the batch write instant.
        let updated = try await countsUpdatedAtMillis(storage)
        try #require(!updated.isEmpty, "the drain wrote no corpus_provider_counts row")
        #expect(updated.allSatisfy { $0 == FiledInstant.writeMillis },
                "counts updated_at values \(updated) are not the batch write instant \(FiledInstant.writeMillis)")
        await engine.dropIngestQueue()
    }

    /// Counts `updated_at` at the drain's write instant, on a young basis that
    /// the seed ingest trained: the two drained records arrive as growth, the
    /// drain's post-commit settle retrains over the grown corpus and publishes
    /// the counts row, and that publication carries the batch's submission
    /// instant. The instant is read three ways: through `CorpusProviderCountsStore`,
    /// through the row store's typed column, and as the raw TEXT the SQLite file
    /// holds. Twin of Rust `g6_drain_stamps_counts_with_the_batch_submission_instant`.
    /// The 9_000_000_000 ms instant is 1970-04-15T04:00:00Z, which a seconds count
    /// stored in a millisecond column would not reproduce.
    @Test("G6 (counts): the drain stores corpus_provider_counts.updated_at as exactly the write instant")
    func g6CountsRowStoresTheWriteInstantTypedAndRaw() async throws {
        let fileURL = TestScratch.directory
            .appendingPathComponent("counts-instant-\(UUID().uuidString).sqlite3")
        let storage = try await runBlockingTestWork {
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: fileURL, busyTimeout: 5.0)))
        }
        let lease = try Self.holdEncodeLease(in: TestScratch.directory)
        defer { lease.release() }
        let provider = RandomIndexingProvider()
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: provider)])
        // The seed ingest trains the basis; the records below arrive as growth.
        try await engine.ingest("seed harbour", contentID: "seed",
                                now: FiledInstant.file)
        let documents = CorpusDocumentStore(storage: storage)
        let texts = ["one harbour", "two ferry"]
        for (index, text) in texts.enumerated() {
            try await documents.put(text, id: "c-\(index)",
                                    now: FiledInstant.date(FiledInstant.fileMillis + Int64(index) * 1_000))
        }
        let items: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] =
            texts.enumerated().map { item in
                (change: CorpusContentChange.upsert(
                    id: "c-\(item.offset)", revision: 1,
                    digest: CorpusContentDigest.digest(item.element)),
                 cursor: nil, writeInstant: FiledInstant.write)
            }
        try await engine.enqueueChangeBatch(items)
        #expect(try await engine.drainContentQueueOnce() == 2)

        // The typed store read.
        let row = try #require(
            try await CorpusProviderCountsStore(storage: storage)
                .load(modelID: provider.modelID, modelVersion: provider.modelVersion),
            "the drain persisted no counts row for \(provider.modelID)")
        #expect(row.updatedAt == FiledInstant.write,
                "the counts row carries \(row.updatedAt), not the write instant \(FiledInstant.write)")
        // The row store's typed column, for every provider generation.
        let typed = try await countsUpdatedAtMillis(storage)
        #expect(!typed.isEmpty && typed.allSatisfy { $0 == FiledInstant.writeMillis },
                "counts updated_at values \(typed) are not the write instant \(FiledInstant.writeMillis)")
        // The raw column text in the estate file, decoded to its instant.
        let raw = try await runBlockingTestWork {
            try rawCountsUpdatedAt(fileURL, modelID: provider.modelID,
                                   modelVersion: provider.modelVersion)
        }
        #expect(raw.hasPrefix("1970-04-15T04:00:00"), "raw updated_at text is \(raw)")
        let fractional = ISO8601DateFormatter()
        fractional.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        let whole = ISO8601DateFormatter()
        whole.formatOptions = [.withInternetDateTime]
        let decoded = try #require(fractional.date(from: raw) ?? whole.date(from: raw),
                                   "raw updated_at text \(raw) is not ISO8601")
        #expect(decoded == FiledInstant.write, "raw updated_at \(raw) decodes to \(decoded)")
        await engine.dropIngestQueue()
    }

    /// G7. A queue payload in the shape a job persisted before the filed-date
    /// change has: the kind, the content ID, the revision and the digest, and no
    /// date key. It decodes, drains, and files its vectors at the record's date.
    @Test("G7: an old job payload with no filed-date key decodes, drains, and files at the record's date")
    func g7OldJobPayloadDrainsAtRecordDate() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try Self.holdEncodeLease(in: TestScratch.directory)
        defer { lease.release() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        let text = "old job corpus row alpha ferry"
        try await CorpusDocumentStore(storage: storage).put(text, id: "a", now: FiledInstant.file)
        try await engine.mountIngestQueue()

        let digest = CorpusContentDigest.digest(text)
        let payload = Data(#"{"kind":"upsert","contentID":"a","revision":1,"digest":"\#(digest)"}"#.utf8)
        let job = Job(
            id: JobID(rawValue: "g7-old-payload"),
            streamID: StreamID(rawValue: "encode"),
            submittedAt: HLC(physicalTime: FiledInstant.writeMillis, logicalCount: 0, nodeID: 1),
            payload: payload)
        let queue = try #require(await engine.ingestQueue)
        _ = try await queue.send(batch: [job])

        #expect(try await engine.drainContentQueueOnce() == 1, "the old payload did not decode and drain")
        #expect(try await engine.ingestQueueDepth().pending == 0)
        let rows = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!rows.isEmpty, "the drained old payload wrote no vector rows for a")
        let wrong = Self.misfiled(rows, expected: FiledInstant.fileMillis)
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(rows.count) rows from the old payload are not filed at the capture date: \(wrong)")
        await engine.dropIngestQueue()
    }
}

// RecordFiledDateTests: retrain and recency tests. The suite and its traits are declared in RecordFiledDateTests.swift.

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
    /// G3. A forced basis retrain followed by the coverage backfill re-embeds
    /// every record under the new basis. Each vector row keeps its own record's
    /// date. The records are captured and indexed at two instants. A third
    /// document is then put without indexing. The active corpus no longer
    /// matches the trained population, so the forced retrain takes the corpus
    /// path and produces a new digest, and the backfill covers the two indexed
    /// records at the write instant. An index call would grow the corpus through
    /// the settle path instead, which is not the path this gate exercises.
    @Test("G3: retrain and coverage backfill keep every vector at its record's date")
    func g3RetrainBackfillKeepsRecordDates() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let engine = try await CorpusContentEngine(
            standaloneOn: storage,
            models: [.default, .randomIndexing(provider: RandomIndexingProvider())])
        let documents = CorpusDocumentStore(storage: storage)
        // Both documents exist before the first index, so the first
        // training sees the whole corpus and no later index grows it.
        var captured: [String: Int64] = [:]
        for k in 0..<2 {
            let id = "g3-\(k)"
            let filed = FiledInstant.fileMillis + Int64(k) * 1_000
            captured[id] = filed
            try await documents.put("harbour term\(k)",
                                    id: id, now: FiledInstant.date(filed))
        }
        for (id, filed) in captured.sorted(by: { $0.key < $1.key }) {
            try await engine.indexContent(id: id, now: FiledInstant.date(filed))
        }

        // The third document is not indexed: it changes the active population
        // the retrain reads, and it is not one of the records the backfill covers.
        try await documents.put("lantern quay",
                                id: "g3-4", now: FiledInstant.date(FiledInstant.fileMillis + 4_000))
        _ = try await engine.trainTrainableSlots(now: FiledInstant.write, force: true)
        var covered = 0
        var written = 0
        repeat {
            written = try await engine.backfillProviderCoverage(now: FiledInstant.write)
            covered += written
        } while written > 0
        // Precondition: the new basis is a new digest, so the backfill covered every record.
        try #require(covered == captured.count,
                     "the backfill covered \(covered) records under the new basis, not \(captured.count)")

        let rows = try await Self.filedVectorRows(storage)
        let wrong = rows.filter { $0.filedAtMillis != captured[$0.itemID] }
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(rows.count) rows are not filed at their record's capture date: \(wrong)")
    }

    /// G4. A drained upsert keeps its write instant on the queue stamp
    /// (`submittedAt`), and its vectors are filed at the record's date.
    @Test("G4: a drained upsert is stamped at its write instant and files at the record's date")
    func g4DrainStampsWriteInstantFilesRecordDate() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try Self.holdEncodeLease(in: TestScratch.directory)
        defer { lease.release() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        let text = "drain corpus row alpha harbour"
        try await CorpusDocumentStore(storage: storage).put(text, id: "a", now: FiledInstant.file)

        try await engine.enqueueChange(
            .upsert(id: "a", revision: 1, digest: CorpusContentDigest.digest(text)),
            cursor: nil, writeInstant: FiledInstant.write)
        let queue = try #require(await engine.ingestQueue)
        let queued = try await queue.liveJobs(stream: StreamID(rawValue: "encode"))
        #expect(queued.map { $0.submittedAt.physicalTime } == [FiledInstant.writeMillis],
                "the queue stamp is \(queued.map { $0.submittedAt.physicalTime }), not the write instant")

        #expect(try await engine.drainContentQueueOnce() == 1)

        let rows = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!rows.isEmpty, "the drain wrote no vector rows for a")
        let wrong = Self.misfiled(rows, expected: FiledInstant.fileMillis)
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(rows.count) drained rows for a are not filed at the capture date: \(wrong)")
        await engine.dropIngestQueue()
    }

    /// G5. Recency orders items by their own filed dates. Three documents are
    /// captured at increasing instants. The reindex that re-embeds them runs at
    /// a later instant, and its order is not the capture order. Each item id
    /// sorts opposite to its date, so an id tie-break cannot produce the
    /// expected order by accident.
    @Test("G5: recency ranks re-embedded records by their filed dates, not by write order")
    func g5RecencyFollowsFiledDates() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        let documents = CorpusDocumentStore(storage: storage)
        // "c" is the newest record.
        let captured: [(id: String, at: Int64)] = [
            ("c", FiledInstant.fileMillis + 2_000),
            ("b", FiledInstant.fileMillis + 1_000),
            ("a", FiledInstant.fileMillis),
        ]
        for item in captured {
            try await documents.put("recency corpus row \(item.id) harbour ferry",
                                    id: item.id, now: FiledInstant.date(item.at))
        }
        // Index in reverse, at the later instant.
        for id in ["a", "b", "c"] {
            try await engine.indexContent(id: id, now: FiledInstant.write)
        }
        try await engine.reindex(now: FiledInstant.write)

        let recent = try await engine.sharedVectorStore.recentItemIDs(limit: 3)
        #expect(recent == ["c", "b", "a"],
                "recency is \(recent); expected newest filed date first, c then b then a")
    }
}

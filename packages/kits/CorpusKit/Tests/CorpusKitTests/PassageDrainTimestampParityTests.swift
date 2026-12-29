#if CORPUSKIT_STANDALONE_PASSAGES
// The same timestamp rules on the optional standalone token-window policy;
// twin of the `passages` module in drain_timestamp_parity_tests.rs. Coverage
// is batch-timed here because Swift's drain stamps it with `batchNow`.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SynapseKit
import Testing
@testable import CorpusKit

private enum PassageDrainText {
    // Eight tokens under a 4-token window with 1 token of overlap: three
    // passages per record, never the whole-content fallback.
    static let a = "harbour ferry and tide under grey northern skies"
    static let b = "copper lantern in the orchard beside quiet walls"
    static let c = "signal bridge over the meadow near old mills"
    static let policy = CorpusIndexUnitPolicy.tokenWindows(windowTokens: 4, overlapTokens: 1)
}

private func stringColumn(_ row: StorageRow, _ column: String) -> String? {
    guard case let .text(value)? = row[column] else { return nil }
    return value
}

// Vector rows derived from `id`: its whole-content key or its passage keys.
private func derivedVectorRows(_ storage: any Storage, id: String) async throws -> [StorageRow] {
    try await storage.rowStore.query(table: "vectors", where: nil).filter { row in
        guard let key = stringColumn(row, "item_id") else { return false }
        return key == id || key.hasPrefix("\(id)\u{1F}")
    }
}

// The record is indexed as real passage units: several durable passage rows,
// vector rows keyed by exactly those passages, and no whole-content row.
private func expectPassageUnits(_ storage: any Storage, id: String) async throws {
    let passages = try await storage.rowStore.query(
        table: "corpus_passages",
        where: .eq(Column(table: "corpus_passages", name: "content_id"), .text(id)))
        .compactMap { stringColumn($0, "passage_id") }
    let keys = Set(try await derivedVectorRows(storage, id: id).compactMap { stringColumn($0, "item_id") })
    #expect(passages.count >= 2, "\(id): expected several passages, observed \(passages)")
    #expect(keys == Set(passages), "\(id): vector keys \(keys.sorted()) are not its passages \(passages.sorted())")
    #expect(!keys.contains(id), "\(id): a passage engine wrote a whole-content vector row")
}

private func expectVectorsFiled(_ storage: any Storage, id: String, at expected: Date) async throws {
    let rows = try await derivedVectorRows(storage, id: id)
    try #require(!rows.isEmpty, "no persisted vectors for \(id)")
    for row in rows {
        guard case let .timestamp(actual)? = row["filed_at"] else {
            throw DrainTimestampReadError.missingTimestamp(table: "vectors", column: "filed_at")
        }
        #expect(actual == expected, "vectors \(id): expected \(expected), observed \(actual)")
    }
}

@Suite("Drain timestamp parity, standalone passages", .scratchDirectory)
struct PassageDrainTimestampParityTests {
    @Test("A mid-batch remove keeps passage coverage at batch time")
    func mixedRemoveKeepsPassageCoverageAtBatchTime() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try holdTimestampWorker()
        defer { lease.release() }
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, indexUnit: PassageDrainText.policy, models: [.default])
        try await engine.ingest(PassageDrainText.b, contentID: "b", now: DrainTime.date(20_000))
        try await expectPassageUnits(storage, id: "b")
        let documents = CorpusDocumentStore(storage: storage)
        try await documents.put(PassageDrainText.a, id: "a", now: DrainTime.date(10_000))
        try await documents.put(PassageDrainText.c, id: "c", now: DrainTime.date(30_000))
        try await engine.enqueueChangeBatch([
            (.upsert(id: "a", revision: 1, digest: CorpusContentDigest.digest(PassageDrainText.a)), nil, DrainTime.first),
            (.remove(id: "b", revision: 2), nil, DrainTime.remove),
            (.upsert(id: "c", revision: 1, digest: CorpusContentDigest.digest(PassageDrainText.c)), nil, DrainTime.batch)
        ])
        #expect(try await engine.drainContentQueueOnce() == 3)
        await engine.dropIngestQueue()

        // A drained record under a token-window policy is indexed as passage
        // units, exactly as the direct path indexes it.
        try await expectPassageUnits(storage, id: "a")
        try await expectPassageUnits(storage, id: "c")
        for (id, instant) in [("a", DrainTime.first), ("b", DrainTime.remove), ("c", DrainTime.batch)] {
            try await expectStoredDates(storage, table: "corpus_index_state", dateColumn: "updated_at",
                                        idColumn: "content_id", id: id, expected: instant)
        }
        for (id, filed) in [("a", DrainTime.date(10_000)), ("c", DrainTime.date(30_000))] {
            try await expectVectorsFiled(storage, id: id, at: filed)
            try await expectStoredDates(storage, table: "corpus_provider_coverage", dateColumn: "updated_at",
                                        idColumn: "content_id", id: id, expected: DrainTime.batch)
        }
    }

    @Test("Direct passage indexing keeps coverage at its own write instant")
    func directPassageIndexKeepsCoverageAtItsOwnWriteTime() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, indexUnit: PassageDrainText.policy, models: [.default])
        try await CorpusDocumentStore(storage: storage)
            .put(PassageDrainText.a, id: "a", now: DrainTime.date(10_000))
        try await engine.indexContent(id: "a", now: DrainTime.first)
        try await expectPassageUnits(storage, id: "a")
        try await expectStoredDates(storage, table: "corpus_index_state", dateColumn: "updated_at",
                                    idColumn: "content_id", id: "a", expected: DrainTime.first)
        try await expectVectorsFiled(storage, id: "a", at: DrainTime.date(10_000))
        try await expectStoredDates(storage, table: "corpus_provider_coverage", dateColumn: "updated_at",
                                    idColumn: "content_id", id: "a", expected: DrainTime.first)
    }
}
#endif

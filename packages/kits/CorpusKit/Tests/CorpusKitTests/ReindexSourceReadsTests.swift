import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

/// A retrain reads its sources a batch at a time: the whole-content
/// re-embed resolves each batch of ids with one `records(for:)` call, never
/// a `record(for:)` call per id. On the attached path each `record(for:)` is
/// a drawer query, so one call per id costs one query per drawer.
@Suite("Reindex source reads", .scratchDirectory)
struct ReindexSourceReadsTests {

    /// A source that counts its single-id and batched reads.
    private actor CountingSource: CorpusContentSource {
        let stored: [String: CorpusContentRecord]
        private(set) var single = 0
        private(set) var batched = 0

        init(_ records: [CorpusContentRecord]) {
            stored = Dictionary(uniqueKeysWithValues: records.map { ($0.id, $0) })
        }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            single += 1
            return stored[id]
        }

        func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
            batched += 1
            return stored.filter { ids.contains($0.key) }
        }

        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }

        func activeContentIDs() async throws -> [CorpusContentID] { stored.keys.sorted() }
    }

    @Test func wholeContentReindexReadsSourcesABatchAtATime() async throws {
        let records = (0..<30).map { i -> CorpusContentRecord in
            let text = "tide"
            return CorpusContentRecord(id: String(format: "doc-%02d", i), revision: 1,
                                       digest: CorpusContentDigest.digest(text), text: text,
                                       filedAt: Date(timeIntervalSince1970: 1_000))
        }
        let source = CountingSource(records)
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        let engine = try await CorpusContentEngine(storage: storage, configuration: config,
                                                   source: source, models: [.default])
        try await engine.reindex(now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(await source.single == 0, "no source record is read one id at a time")
        #expect(await source.batched >= 1, "the re-embed reads its batch through records(for:)")
        #expect(try await engine.allIndexStates().count == 30, "every source is indexed, as before")
    }
}

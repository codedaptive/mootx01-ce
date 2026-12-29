// CountsRestoreMissRetrainTests fixtures shared by the split files of the suite declared in CountsRestoreMissRetrainTests.swift.
// Past 150 lines: the setup for CountsRestoreMissRetrainTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CountsRestoreMissRetrainTests {
    // MARK: - Fixture
    /// An attached RI engine over `recordCount` records, trained by one forced
    /// training pass (the corpus path that publishes basis + counts). Training
    /// alone, not a reindex: the gates read only the basis, the counts and the
    /// reference rows, so re-embedding and keyword indexing would be setup cost
    /// with no bearing on any assertion.
    func makeTrainedEstate(recordCount: Int) async throws -> Estate {
        let storage = try makeScratchStorage()
        let source = RestoreMissSource()
        for i in 0..<recordCount { await source.put(i) }
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        _ = try await engine.trainTrainableSlots(now: Self.setupNow, force: true)
        try #require(try await basisRow(storage)?.trainedChunkCount == recordCount,
                     "setup: training must publish a basis over \(recordCount) records")
        return Estate(storage: storage, source: source, engine: engine)
    }

    /// Raw delete of the RI counts row under the current key. Term payload rows
    /// stay, as damage that removes only the counts row leaves them.
    func deleteCountsRow(_ storage: any Storage) async throws {
        let deleted = try await storage.rowStore.delete(
            table: "corpus_provider_counts",
            where: .and([
                .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(Self.riModelID)),
                .eq(Column(table: "corpus_provider_counts", name: "model_version"), .text(Self.riModelVersion)),
            ]))
        try #require(deleted == 1, "setup: expected one RI counts row to delete, deleted \(deleted)")
    }

    /// Rewrite the stored counts blob, keeping the row's anchors.
    func rewriteCountsBlob(_ storage: any Storage, _ transform: (Data) -> Data) async throws {
        let store = CorpusProviderCountsStore(storage: storage)
        let row = try #require(try await store.load(modelID: Self.riModelID, modelVersion: Self.riModelVersion),
                               "setup: no RI counts row to rewrite")
        try await store.upsert(PersistedCounts(
            modelID: Self.riModelID, modelVersion: Self.riModelVersion, counts: transform(row.counts),
            documentCount: row.documentCount, vocabSize: row.vocabSize, updatedAt: row.updatedAt))
    }

    /// The empty invalidation sentinel `mootx01 upgrade` writes.
    func writeSentinel(_ storage: any Storage) async throws {
        try await rewriteCountsBlob(storage) { _ in CorpusProviderCountsStore.invalidatedCountsSentinel }
    }

    /// Admit records N..<N+M through the ordinary ingest path.
    func admitExtra(_ estate: Estate) async throws {
        for i in Self.trainedCount..<(Self.trainedCount + Self.extraCount) {
            await estate.source.put(i)
            _ = try await estate.engine.indexContent(
                id: Self.restoreMissID(i), now: Self.setupNow.addingTimeInterval(Double(i)))
        }
    }

    func pendingReferenceCount(_ storage: any Storage) async throws -> Int {
        try await CorpusProviderCountsStore(storage: storage)
            .references(modelID: Self.riModelID, modelVersion: Self.riModelVersion)
            .filter { !$0.isSubsumed }.count
    }

    func basisRow(_ storage: any Storage) async throws -> PersistedBasis? {
        try await BasisStore(storage: storage).load(modelID: Self.riModelID, modelVersion: Self.riModelVersion)
    }

    /// Records kept in memory; canonical content for an attached engine.
    actor RestoreMissSource: CorpusContentSource {
        private var records: [String: CorpusContentRecord] = [:]

        func put(_ index: Int) {
            let id = restoreMissID(index)
            let text = restoreMissText(index)
            records[id] = CorpusContentRecord(
                id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
                filedAt: Date(timeIntervalSince1970: 1_000))
        }
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
        func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    }

    static func restoreMissID(_ index: Int) -> String { String(format: "crm-%03d", index) }

    /// Varied vocabulary so the counts carry many terms and their vectors differ.
    static func restoreMissText(_ index: Int) -> String {
        let words = ["river", "stone", "lamp", "harbor", "orchard", "copper", "meadow", "signal"]
        return "counts restore record \(index) \(words[index % words.count]) \(words[(index * 3) % words.count]) term\(index % 7)"
    }

    /// N trained records (the young-basis threshold) and M extra (under the growth gate).
    static let trainedCount = 50

    static let extraCount = 10

    static let riModelID = RandomIndexingProvider().modelID

    static let riModelVersion = RandomIndexingProvider().modelVersion

    static let setupNow = Date(timeIntervalSince1970: 1_700_000_000)

    static let trainNow = Date(timeIntervalSince1970: 1_700_100_000)

    /// One attached engine over its own SQLite file and source.
    struct Estate {
        let storage: any Storage
        let source: RestoreMissSource
        let engine: CorpusContentEngine
    }

    /// The counts a clean retrain over N publishes, read from Setup S before any
    /// damage. Setup S is itself a fresh storage and engine over records 0..<N,
    /// trained once, which is the contract's definition of a clean retrain, so
    /// a second estate built only to read the same bytes would be pure setup cost.
    func cleanRetrainCountsOverN(_ estate: Estate) async throws -> CountsSnapshot {
        try #require(try await countsSnapshot(estate.storage), "setup: Setup S wrote no counts row")
    }

    /// The counts a clean retrain publishes: a fresh storage and engine over
    /// records 0..<recordCount, trained once.
    func cleanRetrainCounts(recordCount: Int) async throws -> CountsSnapshot {
        let clean = try await makeTrainedEstate(recordCount: recordCount)
        defer { Task { await clean.storage.close() } }
        return try #require(try await countsSnapshot(clean.storage), "clean retrain wrote no counts row")
    }

    func countsSnapshot(_ storage: any Storage) async throws -> CountsSnapshot? {
        let store = CorpusProviderCountsStore(storage: storage)
        guard let row = try await store.load(modelID: Self.riModelID, modelVersion: Self.riModelVersion)
        else { return nil }
        let payloads = try await store.loadTermPayloads(modelID: Self.riModelID).sorted { $0.term < $1.term }
        return CountsSnapshot(
            counts: row.counts, documentCount: row.documentCount, vocabSize: row.vocabSize,
            terms: payloads.map(\.term), vectors: payloads.map(\.vector))
    }

    /// The counts state the gates compare: the row's bytes and anchors, and the
    /// model's v4 term payloads sorted by term.
    struct CountsSnapshot: Equatable, CustomStringConvertible {
        let counts: Data
        let documentCount: Int
        let vocabSize: Int
        let terms: [String]
        let vectors: [Data]

        var description: String {
            "counts \(counts.count) bytes, documentCount \(documentCount), vocabSize \(vocabSize), \(terms.count) term payloads"
        }
    }
}

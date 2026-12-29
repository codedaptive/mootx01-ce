// A whole-content record's keyword (BM25) document is its verbatim text plus
// its ssc_facts supplement (`CorpusContentRecord.lexicalIndexText`,
// CORPUSKIT_INTERFACE § ssc_facts) on every path that writes one: the queue
// drain, the bulk reindex, and the keyword-only reindex, which also repairs an
// index whose documents were built without the supplement.
//
// The supplement-only words ("louvre", "cairo") appear in no record's text, so
// a BM25 hit on them proves the supplement reached the posting lists.

import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
import CorpusKitTestSupport
@testable import CorpusKit

/// A source whose records' facts the test can change after the index is built
/// (the repair case: facts present, keyword documents built before they were).
private actor FactsSource: CorpusContentSource {
    private var records: [String: CorpusContentRecord] = [:]

    init(_ records: [CorpusContentRecord]) {
        for record in records { self.records[record.id] = record }
    }

    func setFacts(_ id: String, _ facts: String?) {
        guard let r = records[id] else { return }
        records[id] = CorpusContentRecord(id: r.id, revision: r.revision, digest: r.digest, text: r.text,
                                          filedAt: r.filedAt,
                                          denseCompositionText: r.denseCompositionText, sscFacts: facts)
    }

    func drop(_ id: String) { records[id] = nil }

    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
    func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
}

private func record(_ id: String, _ text: String, _ facts: String?) -> CorpusContentRecord {
    CorpusContentRecord(
        id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
        filedAt: Date(timeIntervalSince1970: 1_000), sscFacts: facts)
}

/// Three records: two carry facts whose words appear nowhere in any text.
private func records(withFacts: Bool) -> [CorpusContentRecord] {
    [
        record("m1", "museum galleries",
               withFacts ? "entity: louvre, place: paris" : nil),
        record("m2", "river lunch", withFacts ? "entity: snake, place: cairo" : nil),
        record("m3", "evening reading", nil),
    ]
}

private let now = Date(timeIntervalSince1970: 1_700_000_000)

private func open(_ source: FactsSource) async throws -> CorpusContentEngine {
    try await CorpusContentEngine(
        storage: try await runBlockingTestWork { try makeScratchStorage() },
        configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
        source: source,
        models: [.randomIndexing(provider: RandomIndexingProvider())])
}

private func hitIDs(_ engine: CorpusContentEngine, _ query: String) async throws -> [String] {
    try await engine.bm25TopK(query: query, limit: 10).map(\.id)
}

/// Bit patterns, so "the same documents" means the same BM25 scores exactly.
private func scores(_ engine: CorpusContentEngine, _ query: String) async throws -> [String] {
    try await engine.bm25TopK(query: query, limit: 10).map { "\($0.id):\($0.score.bitPattern)" }
}

private let probe = "louvre paris river evening"

private actor KeywordEvent {
    private var signalled = false
    private var waiter: CheckedContinuation<Void, Never>?
    func signal() { signalled = true; waiter?.resume(); waiter = nil }
    func reset() { signalled = false }
    func wait() async {
        if signalled { return }
        await withCheckedContinuation { waiter = $0 }
    }
}

private actor GatedKeywordSource: CorpusContentSource {
    let documents: [CorpusContentRecord]
    let reached = KeywordEvent()
    let proceed = KeywordEvent()
    private var armed = false
    init(_ documents: [CorpusContentRecord]) { self.documents = documents }
    func arm() { armed = true }
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { documents.first { $0.id == id } }
    func activeContentIDs() async throws -> [CorpusContentID] { documents.map(\.id).sorted() }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
        if armed {
            armed = false
            await reached.signal()
            await proceed.wait()
        }
        return Dictionary(uniqueKeysWithValues: documents.filter { ids.contains($0.id) }.map { ($0.id, $0) })
    }
}

private final class SignallingKeywordStorage: Storage {
    let inner: any Storage
    let attempted = KeywordEvent()
    init(_ inner: any Storage) { self.inner = inner }
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        await attempted.signal()
        return try await inner.transaction(isolation: isolation, block)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

@Suite("keyword documents carry the ssc_facts supplement", .serialized, .scratchDirectory)
struct KeywordSupplementTests {

    @Test("lexicalIndexText is the verbatim text plus the supplement")
    func lexicalIndexTextComposition() {
        #expect(record("a", "plain words", "entity: louvre, place: paris").lexicalIndexText
                == "plain words entity: louvre, place: paris")
        #expect(record("b", "plain words", nil).lexicalIndexText == "plain words")
    }

    @Test("the queue drain indexes the supplement")
    func theQueueDrainIndexesTheSupplement() async throws {
        let source = FactsSource(records(withFacts: true))
        let engine = try await open(source)
        try await engine.mountIngestQueue()
        let queue = try #require(await engine.ingestQueue)
        let completions = try queueTerminalEvents(queue)
        var items: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for r in records(withFacts: true) {
            items.append((change: .upsert(id: r.id, revision: r.revision, digest: r.digest), cursor: nil, writeInstant: now))
        }
        try await engine.enqueueChangeBatch(items)
        try await awaitTerminalJobs(completions, count: items.count, stream: CorpusContentEngine.encodeStreamID)
        #expect(try await hitIDs(engine, "louvre") == ["m1"])
        #expect(try await hitIDs(engine, "cairo") == ["m2"])
        // The verbatim text is still indexed beside the supplement.
        #expect(try await hitIDs(engine, "galleries") == ["m1"])
        await engine.dropIngestQueue()
    }

    @Test("the bulk reindex indexes the supplement and is idempotent")
    func theBulkReindexIndexesTheSupplementAndIsIdempotent() async throws {
        let engine = try await open(FactsSource(records(withFacts: true)))
        try await engine.reindex(now: now)
        #expect(try await hitIDs(engine, "louvre") == ["m1"])
        #expect(try await hitIDs(engine, "cairo") == ["m2"])
        let first = try await scores(engine, probe)
        try await engine.reindex(now: now)
        #expect(try await scores(engine, probe) == first)
    }

    @Test("the keyword reindex is idempotent")
    func theKeywordReindexIsIdempotent() async throws {
        let engine = try await open(FactsSource(records(withFacts: true)))
        try await engine.reindex(now: now)
        let before = try await scores(engine, probe)
        let report = try await engine.reindexKeywords()
        #expect(report == .init(reindexed: 3, missing: 0))
        #expect(try await scores(engine, probe) == before)
        #expect(try await engine.reindexKeywords() == report)
        #expect(try await scores(engine, probe) == before)
    }

    @Test("the keyword reindex repairs an index built without the supplement")
    func theKeywordReindexRepairsAnIndexBuiltWithoutTheSupplement() async throws {
        // The flaw: keyword documents composed from the text alone.
        let source = FactsSource(records(withFacts: false))
        let engine = try await open(source)
        try await engine.reindex(now: now)
        await source.setFacts("m1", "entity: louvre, place: paris")
        await source.setFacts("m2", "entity: snake, place: cairo")
        #expect(try await hitIDs(engine, "louvre").isEmpty, "the supplement is not yet in the index")
        let statesBefore = try await engine.allIndexStates()

        let report = try await engine.reindexKeywords()

        #expect(report == .init(reindexed: 3, missing: 0))
        #expect(try await hitIDs(engine, "louvre") == ["m1"])
        #expect(try await hitIDs(engine, "cairo") == ["m2"])
        // Keyword-only: no checkpoint moved, so nothing was re-imported or re-encoded.
        #expect(try await engine.allIndexStates() == statesBefore)
        // The repaired index equals one built with the facts from the start.
        let fresh = try await open(FactsSource(records(withFacts: true)))
        try await fresh.reindex(now: now)
        #expect(try await scores(engine, probe) == scores(fresh, probe))
    }

    /// SPEC I-23; twin: bm25_estate_connection_tests.keyword_reindex_waits_for_an_open_estate_transaction_instead_of_failing.
    @Test func keywordReindexWaitsForAnOpenEstateTransactionInsteadOfFailing() async throws {
        let backing = try makeScratchStorage()
        let storage = SignallingKeywordStorage(backing)
        let docs = [record("doc-a", "quick brown fox", nil),
                    record("doc-b", "estate capture window", nil),
                    record("doc-c", "estate connection postings", nil)]
        let source = GatedKeywordSource(docs)
        let engine = try await CorpusContentEngine(storage: storage,
            configuration: try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        for doc in docs { try await engine.indexContent(id: doc.id, now: now) }
        await storage.attempted.reset()
        await source.arm()
        let reindex = Task { try await engine.reindexKeywords() }
        await source.reached.wait()
        let held = KeywordEvent()
        let release = KeywordEvent()
        let holder = Task {
            try await backing.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.update(table: "corpus_index_state", values: ["digest": .text(docs[0].digest)],
                    where: .eq(Column(table: "corpus_index_state", name: "content_id"), .text(docs[0].id)))
                await held.signal()
                await release.wait()
            }
        }
        await held.wait()
        await source.proceed.signal()
        await storage.attempted.wait()
        await release.signal()
        try await holder.value
        let report = try await reindex.value
        #expect(report == .init(reindexed: docs.count, missing: 0))
        #expect(Set(try await engine.bm25TopK(query: "estate connection", limit: 3).map(\.id)) == ["doc-b", "doc-c"])
    }

    @Test("a checkpointed id without a source record is counted missing")
    func aCheckpointedIDWithoutASourceRecordIsCountedMissing() async throws {
        let source = FactsSource(records(withFacts: true))
        let engine = try await open(source)
        try await engine.reindex(now: now)
        await source.drop("m3")
        #expect(try await engine.reindexKeywords() == .init(reindexed: 2, missing: 1))
    }
}

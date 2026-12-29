// Joins CorpusContentEngine writers, claims and persisted vector rows on real SQLite (S-505).
// Rust twin: tests/integration/lane_one_writer_sqlite_tests.rs.
import CorpusKitProviders
import CorpusKitWholeRecordDense
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import Testing
@testable import CorpusKit

enum LaneOneWriter: String, CaseIterable, Sendable {
    case batch, wholeDrain, direct, backfill, reconcile, recompose
#if CORPUSKIT_STANDALONE_PASSAGES
    case passageDrain
#endif
}

@Suite("Corpus writers join SQLite claims and float rows", .serialized)
struct LaneOneWriterSQLiteTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let model = "random-indexing-v1"
    private static let laneOne = VectorRepresentationKey(
        modelID: model, modelVersion: "1.1.0", vectorIndex: 1)

    private struct WriterPhaseFailure: Error {
        let phase: String
        let underlying: any Error
    }

    private struct Fixture {
        let storage: SQLiteStorage
        let source: CorpusDocumentStore
        var engine: CorpusContentEngine
        let configuration: CorpusContentConfiguration
    }

    private static func rows(_ storage: any Storage, table: String,
                             predicate: StoragePredicate) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
    }

    private static var floatRows: StoragePredicate {
        .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(model)),
            .eq(Column(table: "vectors", name: "vector_index"), .int(1))
        ])
    }

    private static var modelCoverage: StoragePredicate {
        .eq(Column(table: "corpus_provider_coverage", name: "model_id"), .text(model))
    }

    private static func makeFixture(storage: SQLiteStorage, writer: LaneOneWriter,
                                    released: Bool) async throws -> Fixture {
        var policy: CorpusIndexUnitPolicy = .wholeContent
#if CORPUSKIT_STANDALONE_PASSAGES
        if writer == .passageDrain { policy = .tokenWindows(windowTokens: 4, overlapTokens: 1) }
#endif
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: policy)
        let source = CorpusDocumentStore(storage: storage)
        let models: [EmbeddingModel] = released
            ? [.randomIndexing(provider: RandomIndexingProvider())] : [.deterministic]
        var engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source, models: models)
        try await source.put("harbour ferry and tide", id: "seed-a", now: now)
        try await source.put("copper lantern and harbour", id: "seed-b", now: now)
        try await engine.reindex(now: now)
        let claims = VectorRepresentationClaims(storage: storage)
        if released {
            try #require(try await claims.claims(consumer: "corpus").contains(laneOne))
            try #require(try await !rows(storage, table: "vectors", predicate: floatRows).isEmpty,
                         "release a lane that really held float rows")
            try #require(try await rows(storage, table: "corpus_provider_coverage", predicate: modelCoverage).count == 2)
            try await claims.releaseClaim(consumer: "corpus", key: laneOne)
            _ = try await storage.rowStore.delete(table: "vectors", where: floatRows)
            if writer == .backfill || writer == .reconcile {
                let removed = try await storage.rowStore.delete(table: "corpus_provider_coverage", where: .and([
                    modelCoverage,
                    .eq(Column(table: "corpus_provider_coverage", name: "content_id"), .text("seed-a"))
                ]))
                try #require(removed == 1, "leave another coverage row so the provider is not new")
            }
            if writer == .reconcile {
                engine = try await CorpusContentEngine(
                    storage: storage, configuration: configuration, source: source,
                    models: [.randomIndexing(provider: RandomIndexingProvider()), .deterministic])
            }
        } else {
            engine = try await CorpusContentEngine(
                storage: storage, configuration: configuration, source: source,
                models: [.deterministic, .randomIndexing(provider: RandomIndexingProvider())])
            _ = try await engine.trainTrainableSlots(now: now)
            try #require(try await rows(storage, table: "corpus_provider_coverage", predicate: modelCoverage).isEmpty,
                         "training must not pre-cover the new provider")
        }
        try #require(try await !claims.claims(consumer: "corpus").contains(laneOne))
        try #require(try await rows(storage, table: "vectors", predicate: floatRows).isEmpty)
        return Fixture(storage: storage, source: source, engine: engine, configuration: configuration)
    }

    private static func exercise(_ writer: LaneOneWriter, fixture: Fixture) async throws {
        let engine = fixture.engine
        switch writer {
        case .batch:
            try await fixture.source.put("harbour ferry and lantern", id: "writer-new", now: now)
            try await engine.reindex(now: now)
            #expect(try await engine.indexedContentIDs().contains("writer-new"))
        case .direct:
            try await fixture.source.put("harbour ferry and lantern", id: "writer-new", now: now)
            try await engine.indexContent(id: "writer-new", now: now)
            #expect(try await engine.indexedContentIDs().contains("writer-new"))
        case .wholeDrain:
            try await drain(fixture)
#if CORPUSKIT_STANDALONE_PASSAGES
        case .passageDrain:
            try await drain(fixture)
            let passages = try await rows(fixture.storage, table: "corpus_passages", predicate:
                .eq(Column(table: "corpus_passages", name: "content_id"), .text("writer-new")))
            #expect(!passages.isEmpty, "this must take the passage branch, not the whole-content branch")
#endif
        case .backfill:
            #expect(try await engine.backfillProviderCoverage(now: now) > 0)
            #expect(try await engine.coveredCount(modelID: model) == 2)
        case .reconcile:
            try await engine.reconcileConfiguredProviders(now: now)
            #expect(try await engine.backfillProviderCoverage(now: now) > 0)
            #expect(try await engine.coveredCount(modelID: model) == 2)
        case .recompose:
            #expect(try await engine.recomposeDenseVector(id: "seed-a"))
        }
    }

    private static func drain(_ fixture: Fixture) async throws {
        // Keep the real queue but cancel and join its automatic worker first.
        // The explicit drain below then owns this job, without a scheduling race.
        try await fixture.engine.mountIngestQueue()
        let worker = try #require(await fixture.engine.ingestDrainWorker)
        worker.cancel()
        await worker.value
        let record = try await fixture.source.put(
            "harbour ferry and lantern beside the copper quay", id: "writer-new", now: now)
        try await fixture.engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: "writer-cursor", writeInstant: now)
        #expect(try await fixture.engine.drainContentQueueOnce() == 1)
        await fixture.engine.dropIngestQueue()
        #expect(try await fixture.engine.indexedContentIDs().contains("writer-new"))
    }

    private static func run(_ writer: LaneOneWriter, released: Bool) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("corpus-writer-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        var storage: SQLiteStorage?
        var fixture: Fixture?
        var phase = "open SQLite"
        do {
            let opened = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: root.appendingPathComponent("estate.sqlite"), busyTimeout: 5)))
            storage = opened
            phase = "prepare \(writer.rawValue) fixture (released: \(released))"
            let prepared = try await makeFixture(storage: opened, writer: writer, released: released)
            fixture = prepared
            phase = "exercise \(writer.rawValue) writer (released: \(released))"
            try await exercise(writer, fixture: prepared)
            phase = "read persisted writer outcome"
            let claimed = try await VectorRepresentationClaims(storage: opened).claims(consumer: "corpus")
            let floats = try await rows(opened, table: "vectors", predicate: floatRows)
            if released {
                #expect(!claimed.contains(laneOne), "\(writer): the released claim stays released")
                #expect(floats.isEmpty, "\(writer): the released provider gets no float rows")
            } else {
                #expect(!floats.isEmpty, "\(writer): the new provider really writes float rows")
                // Recompose deliberately registers nothing, even for a new provider.
                #expect(claimed.contains(laneOne) == (writer != .recompose))
            }
            await prepared.engine.dropIngestQueue()
            await opened.close()
        } catch {
            if let fixture { await fixture.engine.dropIngestQueue() }
            if let storage { await storage.close() }
            try FileManager.default.removeItem(at: root)
            throw WriterPhaseFailure(phase: phase, underlying: error)
        }
        try FileManager.default.removeItem(at: root)
    }

    private static var wholeContentWriters: [LaneOneWriter] {
        [.batch, .wholeDrain, .direct, .backfill, .reconcile, .recompose]
    }

    @Test("released providers stay unclaimed and gain no float rows", arguments: wholeContentWriters)
    func releasedEstate(writer: LaneOneWriter) async throws {
        try await Self.run(writer, released: true)
    }

    @Test("new providers gain float rows and only registering writers claim them", arguments: wholeContentWriters)
    func newProvider(writer: LaneOneWriter) async throws {
        try await Self.run(writer, released: false)
    }

#if CORPUSKIT_STANDALONE_PASSAGES
    @Test("released passage providers stay unclaimed and gain no float rows")
    func releasedPassage() async throws {
        try await Self.run(.passageDrain, released: true)
    }

    @Test("new passage providers gain their claim and float rows")
    func newProviderPassage() async throws {
        try await Self.run(.passageDrain, released: false)
    }
#endif
}

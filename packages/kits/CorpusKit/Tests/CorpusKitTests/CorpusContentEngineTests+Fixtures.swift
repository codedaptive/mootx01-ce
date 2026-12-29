// CorpusContentEngineTests fixtures shared by the split files of the suite declared in CorpusContentEngineTests.swift.
// Past 150 lines: the setup for CorpusContentEngineTests's tests; one file keeps the helpers its tests share.

import CorpusKitTestSupport
import CorpusKitProviders
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing
@testable import CorpusKit

extension CorpusContentEngineTests {
    /// Immutable external content for attached-mode indexing without canonical tables.
    struct StaticContentSource: CorpusContentSource {
        let records: [CorpusContentRecord]

        /// Resolve the current record by its canonical content ID.
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            records.first { $0.id == id }
        }

        /// The immutable source has no changes to publish.
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            .empty
        }

        /// Enumerate active IDs in the same sorted order on every call.
        func activeContentIDs() async throws -> [CorpusContentID] {
            records.map(\.id).sorted()
        }
    }

    func attachedRI() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, SQLiteStorage, CorpusContentConfiguration)
    {
        let storage = try makeScratchStorage()
        try await migrateStandaloneProfile(storage)
        let source = CorpusDocumentStore(storage: storage)
        try await source.put("direct training anchor", id: "anchor", now: now)
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now)
        return (engine, source, storage, configuration)
    }

    /// The listed missing ID makes the population guard pass but cannot be resolved.
    struct MissingPendingSource: CorpusContentSource {
        let anchor: CorpusContentRecord
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { id == anchor.id ? anchor : nil }
        func activeContentIDs() async throws -> [CorpusContentID] { [anchor.id, "missing"] }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    }

    /// Enables the fold-safe guard only to exercise the missing-reference exit; no delta is folded.
    final class FoldSafeTestProvider: EmbeddingProvider, TrainableEmbeddingBasis, @unchecked Sendable {
        private let base: RandomIndexingProvider
        init(base: RandomIndexingProvider = RandomIndexingProvider()) { self.base = base }
        var modelID: String { base.modelID }
        var modelVersion: String { base.modelVersion }
        func embed(_ text: String) async throws -> Engram { try await base.embed(text) }
        func embedFloat(_ text: String) async throws -> [Float] { try await base.embedFloat(text) }
        func trainOnCorpus(texts: [String]) { base.trainOnCorpus(texts: texts) }
        func accumulateTraining(texts: [String]) { base.accumulateTraining(texts: texts) }
        func finalizeTraining() { base.finalizeTraining() }
        func serializeBasis() -> Data { base.serializeBasis() }
        func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable {
            FoldSafeTestProvider(base: try RandomIndexingProvider(deserializing: basis))
        }
        func releaseBasis() { base.releaseBasis() }
        func addToCounts(text: String) { base.addToCounts(text: text) }
        func serializeCounts() -> Data { base.serializeCounts() }
        func restoreCounts(from data: Data) throws { try base.restoreCounts(from: data) }
        func finalizeFromCounts() -> Bool { base.finalizeFromCounts() }
        var countsDeltaFoldSafe: Bool { true }
        var countsVocabularySize: Int { base.countsVocabularySize }
    }

    /// Holds the training record read after the source IDs have been snapshotted.
    actor PublicationRaceSource: CorpusContentSource {
        private var recordsByID: [String: CorpusContentRecord]
        private var armed = false
        private var blocked = false
        private var admitted = false
        private var snapshotWaiter: CheckedContinuation<Void, Never>?
        private var admissionWaiter: CheckedContinuation<Void, Never>?
        private var releaseWaiter: CheckedContinuation<Void, Never>?

        init(records: [CorpusContentRecord]) {
            recordsByID = Dictionary(uniqueKeysWithValues: records.map { ($0.id, $0) })
        }

        func add(_ record: CorpusContentRecord) { recordsByID[record.id] = record }
        func arm() { armed = true }
        func waitForSnapshot() async {
            if blocked { return }
            await withCheckedContinuation { snapshotWaiter = $0 }
        }
        func waitForAdmission() async {
            if admitted { return }
            await withCheckedContinuation { admissionWaiter = $0 }
        }
        func releaseSnapshot() { releaseWaiter?.resume(); releaseWaiter = nil }
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            if armed && id == "anchor" {
                armed = false
                blocked = true
                snapshotWaiter?.resume()
                snapshotWaiter = nil
                await withCheckedContinuation { releaseWaiter = $0 }
            } else if blocked && id != "anchor" {
                admitted = true
                admissionWaiter?.resume()
                admissionWaiter = nil
            }
            return recordsByID[id]
        }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
        func activeContentIDs() async throws -> [CorpusContentID] { recordsByID.keys.sorted() }
    }

    var releasedModelLaneOne: VectorRepresentationKey {
        VectorRepresentationKey(modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 1)
    }

    var releasedModelFloatRows: StoragePredicate {
        .and([
            .eq(Column(table: "vectors", name: "model_id"), .text("random-indexing-v1")),
            .eq(Column(table: "vectors", name: "vector_index"), .int(1))
        ])
    }

    func releasedFloatEstate() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, InMemoryStorage)
    {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: store,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await store.put("harbour ferry and tide", id: "seed-a", now: now)
        try await store.put("copper lantern and harbour", id: "seed-b", now: now)
        // Reindex trains the Random Indexing slot and indexes both records, so the
        // slot writes lane-1 float rows (RecallTombstoneFilterTests builds its rows this way).
        try await engine.reindex(now: now)
        try #require(try await engine.coveredCount(modelID: "random-indexing-v1") == 2)

        let claims = VectorRepresentationClaims(storage: storage)
        try #require(try await claims.claims(consumer: "corpus").contains(releasedModelLaneOne))
        try #require(try await !storage.rowStore.query(
            table: "vectors", where: .and([
                releasedModelFloatRows,
                .eq(Column(table: "vectors", name: "item_id"), .text("seed-a"))
            ]), orderBy: [], limit: nil, offset: nil).isEmpty)
        try await claims.releaseClaim(consumer: "corpus", key: releasedModelLaneOne)
        _ = try await storage.rowStore.delete(table: "vectors", where: releasedModelFloatRows)
        try #require(try await !claims.claims(consumer: "corpus").contains(releasedModelLaneOne))
        try #require(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
        return (engine, store, storage)
    }

    /// Open a whole-content engine over a scratch SQLite canonical document store.
    func makeStandalone() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, any Storage)
    {
        let storage = try makeScratchStorage()
        let configuration = try CorpusContentConfiguration(
            mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: store,
            models: [.deterministic])
        return (engine, store, storage)
    }

    /// Read a table's text identities without depending on physical row order.
    func itemIDs(
        _ storage: any Storage, table: String, column: String
    ) async throws -> Set<String> {
        let rows = try await storage.rowStore.query(
            table: table, where: nil, orderBy: [], limit: nil, offset: nil)
        var ids = Set<String>()
        for row in rows {
            if case let .text(value)? = row[column] {
                ids.insert(value)
            }
        }
        return ids
    }
}

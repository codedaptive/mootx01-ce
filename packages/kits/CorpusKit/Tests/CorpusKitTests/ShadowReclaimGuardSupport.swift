// ShadowReclaimGuardSupport.swift
// Past 150 lines: one file keeps the setup this folder's test files share.
//
// Shared fixtures for the B-30 owned-building-shadow tests (CORPUSKIT_SPEC B-30,
// SYNAPSEKIT_SPEC B-16d), and the helpers the drain timestamp parity suites share
// (the last section).
//
// A building shadow is a generation the SynapseKit registry records as
// `shadow_state = 'building'`. A stopped process can leave one behind. B-30 says the
// owning re-embed job ends every building shadow it owns: a completed job publishes
// the orphan's generation G (resume), and any other exit abandons it. These helpers
// stage an orphan the way a stopped process leaves it and read the registry the way
// the existing shadow tests do.
//
// A process restart is simulated by closing the SQLite storage and opening a new
// SQLiteStorage on the same file, with a new VectorStore, engine or provider. Nothing
// in memory carries across the close, which is what the registry-only reads rely on.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
@testable import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

/// An on-disk estate that one test closes and reopens. The configuration is fixed, so
/// every reopen names the same estate ID and the same file.
struct ShadowGuardEstate {
    let configuration: EstateConfiguration

    /// Names a fresh SQLite file inside the test case's scratch directory.
    init(name: String) {
        configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: TestScratch.directory.appendingPathComponent(
                    "shadow-guard-\(name)-\(UUID().uuidString).sqlite3"),
                busyTimeout: 5.0))
    }

    /// Opens the estate's SQLite file. The engine opens its own schemas in its
    /// initializer; provider tests call ``shadowGuardOpenProviderEstate(_:)`` instead.
    func open() throws -> SQLiteStorage {
        try SQLiteStorage(configuration: configuration)
    }
}

/// Opens the schemas the vector store and the provider stores need, the same set the
/// room topic tests open. Opening is idempotent, so a reopened estate can call it again.
func shadowGuardOpenProviderEstate(_ estate: ShadowGuardEstate) async throws -> SQLiteStorage {
    let storage = try estate.open()
    try await storage.open(schema: VectorStore.schemaDeclaration)
    try await storage.migrate(to: BasisStore.schemaDeclaration)
    try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
    try await storage.migrate(to: CorpusProviderCoverageStore.schemaDeclaration)
    return storage
}

/// The serving generation of `modelID`, read from `vector_generations`. Returns 0 when
/// the model has no registry row, which is the value of a model never published.
func shadowGuardServing(_ storage: any Storage, modelID: String) async throws -> Int64 {
    let rows = try await storage.rowStore.query(
        table: "vector_generations",
        where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
        orderBy: [],
        limit: 1,
        offset: nil
    )
    guard let row = rows.first else { return 0 }
    switch row.values["serving_generation"] {
    case .int(let value): return value
    case .text(let text): return Int64(text) ?? 0
    default: return 0
    }
}

/// Every model the registry records as building, mapped to its building generation.
/// A fresh `VectorStore` reads the registry rows directly, so the answer reflects what
/// the estate holds after a reopen, not what an earlier store cached.
func shadowGuardBuilding(_ storage: any Storage) async throws -> [String: Int64] {
    try await VectorStore(storage: storage).buildingShadowGenerations()
}

/// The `item_id` of each `vectors` row of `modelID` at `generation`, one entry per row.
/// Callers count the entries for row totals and compare the set for coverage.
func shadowGuardVectorItemIDs(_ storage: any Storage, modelID: String,
                              generation: Int64) async throws -> [String] {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(generation)),
        ]),
        orderBy: [],
        limit: nil,
        offset: nil
    )
    return rows.compactMap { row -> String? in
        if case .text(let itemID) = row.values["item_id"] { return itemID }
        return nil
    }
}

/// Seeds a published generation for `modelID` with no rows: begin, empty replace, then
/// publish. This is the sequence `reclaimEstateLSA` itself uses, so the seed needs no
/// provider. Returns the generation published, which becomes the serving generation S.
@discardableResult
func shadowGuardPublishEmpty(_ vectors: VectorStore, modelID: String) async throws -> Int64 {
    let allocated = try await vectors.beginShadowGeneration(modelIDs: [modelID])
    let generation = try #require(allocated[modelID])
    try await vectors.replaceModelVectors(modelID: modelID, [])
    try await vectors.publishShadowGeneration(modelIDs: [modelID])
    return generation
}

/// Leaves an orphan the way a stopped process does: begins a shadow for `modelID`,
/// optionally writes one vector row into it, and returns without publishing or
/// abandoning. The returned value is the orphan's generation G. The row is written
/// with `addPayload`, so it routes into the building shadow, not the serving generation.
@discardableResult
func shadowGuardLeaveOrphan(_ vectors: VectorStore, modelID: String,
                            ghostItemID: String? = nil, now: Date) async throws -> Int64 {
    let allocated = try await vectors.beginShadowGeneration(modelIDs: [modelID])
    let generation = try #require(allocated[modelID])
    if let ghostItemID {
        try await vectors.addPayload(
            itemID: ghostItemID,
            vectorIndex: 1,
            payload: VectorPayload(floats: [0.25, 0.5, 0.75]),
            modelID: modelID,
            modelVersion: "orphan-v1",
            filedAt: now)
    }
    return generation
}

/// Standalone engine with one trainable random-indexing slot, built the way the existing
/// shadow tests build theirs. The model ID of that slot is `random-indexing-v1`.
func shadowGuardRIEngine(_ storage: any Storage,
                         source: any CorpusContentSource) async throws -> CorpusContentEngine {
    let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
    return try await CorpusContentEngine(
        storage: storage,
        configuration: configuration,
        source: source,
        models: [.randomIndexing(provider: RandomIndexingProvider())])
}

/// In-memory canonical content for the engine tests. The source is not part of the
/// estate, so the same instance serves both processes, as a caller's content store would.
actor ShadowGuardContentSource: CorpusContentSource {
    private var records: [String: CorpusContentRecord] = [:]

    func put(id: String, text: String) {
        let digest = CorpusContentDigest.digest(text)
        let revision: Int64 = (records[id].map { $0.revision } ?? 0) + 1
        records[id] = CorpusContentRecord(
            id: id, revision: revision, digest: digest, text: text, filedAt: Date(timeIntervalSince1970: 1_000))
    }

    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
        records[id]
    }

    func activeContentIDs() async throws -> [CorpusContentID] {
        records.keys.sorted()
    }

    /// The budget path reads at most `limit` IDs, so a bounded reindex can see that the
    /// corpus is larger than its document limit.
    func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
        Array(records.keys.sorted().prefix(limit))
    }

    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
        // The reindex tests read through activeContentIDs and record(for:), not the feed.
        .empty
    }
}

// MARK: - Drain timestamp parity helpers
//
// Shared helpers of the drain timestamp parity suites: the lease that holds
// the background worker off the queue, and the persisted-date check.

enum DrainTimestampReadError: Error {
    case missingTimestamp(table: String, column: String)
    case leaseHeld
}

// A future heartbeat keeps the worker off this queue without sleeps; only the
// explicit public drain can claim the mixed batch in submission order.
func holdTimestampWorker() throws -> DrainLease {
    let lease = DrainLease(directory: TestScratch.directory, stream: "encode",
                           instanceToken: "drain-timestamp-parity-tests")
    guard lease.tryAcquire(now: Date().addingTimeInterval(3600)) else {
        throw DrainTimestampReadError.leaseHeld
    }
    return lease
}

func expectStoredDates(
    _ storage: any Storage, table: String, dateColumn: String,
    idColumn: String, id: String, expected: Date
) async throws {
    let rows = try await storage.rowStore.query(
        table: table, where: .eq(Column(table: table, name: idColumn), .text(id)),
        orderBy: [], limit: nil, offset: nil)
    try #require(!rows.isEmpty, "no persisted dates for \(table) \(id)")
    for row in rows {
        guard case let .timestamp(actual)? = row[dateColumn] else {
            throw DrainTimestampReadError.missingTimestamp(table: table, column: dateColumn)
        }
        #expect(actual == expected, "\(table) \(id): expected \(expected), observed \(actual)")
    }
}

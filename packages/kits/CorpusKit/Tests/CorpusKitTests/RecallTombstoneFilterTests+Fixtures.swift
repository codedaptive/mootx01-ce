// RecallTombstoneFilterTests fixtures shared by the split files of the suite declared in RecallTombstoneFilterTests.swift.
// Past 150 lines: the setup for RecallTombstoneFilterTests's tests; one file keeps the helpers its tests share.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKit

extension RecallTombstoneFilterTests {
    /// The consumer name of a lane other than the corpus. Any name other than
    /// `CorpusContentEngine`'s claims consumer ("corpus") counts as another consumer.
    static let foreignConsumer = "foreign-consumer"

    /// The vector lanes the engine writes and claims for a whole-content record.
    static let claimedLanes: [Int64] = [0, 1]

    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    static let idA = "a"

    static let textA = "quick brown fox jumps"

    static let idB = "b"

    static let textB = "quick brown fox sleeps"

    static let idC = "c"

    static let textC = "slow green turtle"

    /// The documents a, b and c, in ingest order.
    static let abcDocs: [(id: CorpusContentID, text: String)] = [
        (idA, textA),
        (idB, textB),
        (idC, textC),
    ]

    /// One engine over the fixture documents, with the identities the claims need.
    struct Fixture {
        let storage: any Storage
        let engine: CorpusContentEngine
        /// The trainable slot's modelID, read from the provider instance the engine holds.
        let riModelID: String
        /// The trainable slot's modelVersion, read from the same provider instance.
        let riModelVersion: String
    }

    /// A standalone engine with `docs` stored and indexed. No foreign claim is registered
    /// here; each test decides whether the foreign consumer holds one.
    static func makeFixture(_ docs: [(id: CorpusContentID, text: String)]) async throws -> Fixture {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let ri = RandomIndexingProvider()
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: ri), .deterministic])
        let documents = CorpusDocumentStore(storage: storage)
        for doc in docs {
            try await documents.put(doc.text, id: doc.id, now: now)
        }
        try await engine.reindex(now: now)
        return Fixture(storage: storage, engine: engine,
                       riModelID: ri.modelID, riModelVersion: ri.modelVersion)
    }

    /// The engine registers its own claims first. The foreign consumer then claims the
    /// trainable slot's representation in every claimed lane.
    static func registerForeignClaims(_ fixture: Fixture) async throws {
        try await fixture.engine.registerClaims(now: now)
        let claims = VectorRepresentationClaims(storage: fixture.storage)
        for lane in claimedLanes {
            try await claims.registerClaim(
                consumer: foreignConsumer, key: riKey(fixture, lane: lane), now: now)
        }
    }

    /// The claim key for the trainable slot's representation in `lane`.
    static func riKey(_ fixture: Fixture, lane: Int64) -> VectorRepresentationKey {
        VectorRepresentationKey(
            modelID: fixture.riModelID, modelVersion: fixture.riModelVersion, vectorIndex: Int(lane))
    }

    /// One `vectors` row, read back as the fields the contract names.
    struct VectorRow: Sendable {
        let itemID: String
        let modelID: String
        let vectorIndex: Int64
        let generation: Int64
    }

    /// Every `vectors` row matching `predicate`, across all generations.
    static func vectorRows(
        _ storage: any Storage, where predicate: StoragePredicate?
    ) async throws -> [VectorRow] {
        let rows = try await storage.rowStore.query(
            table: "vectors", where: predicate, orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row -> VectorRow? in
            guard case let .text(itemID)? = row["item_id"],
                  case let .text(modelID)? = row["model_id"],
                  case let .int(vectorIndex)? = row["vector_index"],
                  case let .int(generation)? = row["generation"] else { return nil }
            return VectorRow(itemID: itemID, modelID: modelID,
                             vectorIndex: vectorIndex, generation: generation)
        }
    }

    /// Every row, in any generation and model, that belongs to `itemID`.
    static func rowsOf(_ itemID: String, _ storage: any Storage) async throws -> [VectorRow] {
        try await vectorRows(storage, where: .eq(Column(table: "vectors", name: "item_id"), .text(itemID)))
    }

    /// The trainable slot's rows for `itemID`, in every generation.
    static func riRows(_ itemID: String, _ fixture: Fixture) async throws -> [VectorRow] {
        try await rowsOf(itemID, fixture.storage).filter { $0.modelID == fixture.riModelID }
    }

    /// The index-state row for `id`, or nil when the engine holds none.
    static func indexState(_ id: CorpusContentID, _ fixture: Fixture) async throws -> CorpusIndexState? {
        try await fixture.engine.allIndexStates().first { $0.contentID == id }
    }

    /// The whole-millisecond instant of `date` as epoch milliseconds, rounded. The clock gate
    /// compares these as Double, so no narrowing conversion is involved.
    func epochMillis(_ date: Date) -> Double {
        (date.timeIntervalSince1970 * 1000).rounded()
    }

    /// The recall and keyword probe for the a/b pair.
    static let queryText = "quick brown fox"

    /// Thirty-three exact-query documents outrank one live document with no query
    /// terms. The live text must not tie the crowd: "live" sorts before "r00" and
    /// would otherwise escape the first pool without exercising widening.
    static let crowdText = Self.queryText

    static let liveID = "live"

    static let liveText = "slow green turtle"

    /// Exceeds recall's max(limit * 4, 32) first pool at limit 1.
    static let crowdCount = 33

    /// The identifier of the crowd document at `index`, "r00" through "r32".
    func crowdID(_ index: Int) -> CorpusContentID {
        String(format: "r%02d", index)
    }

    /// The thirty-three crowd documents followed by the live document, in ingest order.
    func crowdDocs() -> [(id: CorpusContentID, text: String)] {
        (0..<Self.crowdCount).map { (id: crowdID($0), text: Self.crowdText) } + [(id: Self.liveID, text: Self.liveText)]
    }
}

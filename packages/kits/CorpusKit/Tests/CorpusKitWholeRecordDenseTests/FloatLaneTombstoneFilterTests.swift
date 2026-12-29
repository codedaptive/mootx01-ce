// FloatLaneTombstoneFilterTests.swift
//
// Float-lane half of ruling R-71 (CORPUSKIT_SPEC I-25; the cases below are labelled
// T3 and the float half of T4). The recall half lives in CorpusKitTests/RecallTombstoneFilterTests.swift.
//
// Rule under test. A content ID removed through `removeContent(id:now:)` is a
// tombstone. When another consumer claims the representation family of its float
// rows (vector_index 1), those rows survive removal. The per-signal float lane must
// still never return the tombstoned ID, neither unscoped nor scoped to a candidate
// set, and must not let tombstones use up the candidate pool.
//
// Fixture. Identical to RecallTombstoneFilterTests.swift, which keeps the same
// explanations:
// - A standalone engine over two slots. Slot 0 is the trainable Random Indexing
//   provider; slot 1 is the stateless deterministic provider. The deterministic
//   provider opts out of the float lane, so the random-indexing signal is the one
//   that carries float hits.
// - The foreign consumer claims slot 0's representation in lanes 0 and 1, after the
//   engine has registered its own claims.
// - Documents: a = "quick brown fox jumps", b = "quick brown fox sleeps",
//   c = "slow green turtle". Each fixture stores the documents, then runs `reindex(now:)`.
//
// Only float reads take the shared telemetry lock; canonical setup is independent.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKit
import CorpusKitWholeRecordDense

/// The consumer name of a lane other than the corpus.
private let foreignConsumer = "foreign-consumer"

/// The vector lanes the engine writes and claims for a whole-content record.
private let claimedLanes: [Int64] = [0, 1]

private let now = Date(timeIntervalSince1970: 1_700_000_000)

private let idA = "a"
private let textA = "quick brown fox jumps"
private let idB = "b"
private let textB = "quick brown fox sleeps"
private let idC = "c"
private let textC = "slow green turtle"

/// The float-lane probe for the a/b pair.
private let queryText = "quick brown fox"

/// The documents a, b and c, in ingest order.
private let abcDocs: [(id: CorpusContentID, text: String)] = [
    (idA, textA),
    (idB, textB),
    (idC, textC),
]

/// One engine over the fixture documents, with the identities the claims need.
private struct Fixture {
    let storage: any Storage
    let engine: CorpusContentEngine
    /// The trainable slot's modelID, read from the provider instance the engine holds.
    let riModelID: String
    /// The trainable slot's modelVersion, read from the same provider instance.
    let riModelVersion: String
}

/// A standalone engine with `docs` stored and indexed. No foreign claim is registered
/// here; each test decides whether the foreign consumer holds one.
private func makeFixture(_ docs: [(id: CorpusContentID, text: String)]) async throws -> Fixture {
    let storage = try makeScratchStorage()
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
private func registerForeignClaims(_ fixture: Fixture) async throws {
    try await fixture.engine.registerClaims(now: now)
    let claims = VectorRepresentationClaims(storage: fixture.storage)
    for lane in claimedLanes {
        try await claims.registerClaim(
            consumer: foreignConsumer,
            key: VectorRepresentationKey(
                modelID: fixture.riModelID, modelVersion: fixture.riModelVersion,
                vectorIndex: Int(lane)),
            now: now)
    }
}

/// One `vectors` row, read back as the fields the contract names.
private struct VectorRow: Sendable {
    let itemID: String
    let modelID: String
    let vectorIndex: Int64
    let generation: Int64
}

/// Every `vectors` row matching `predicate`, across all generations.
private func vectorRows(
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
private func rowsOf(_ itemID: String, _ storage: any Storage) async throws -> [VectorRow] {
    try await vectorRows(storage, where: .eq(Column(table: "vectors", name: "item_id"), .text(itemID)))
}

/// The trainable slot's rows for `itemID`, in every generation.
private func riRows(_ itemID: String, _ fixture: Fixture) async throws -> [VectorRow] {
    try await rowsOf(itemID, fixture.storage).filter { $0.modelID == fixture.riModelID }
}

/// The candidate IDs of a `.hits` outcome in ranked order, or nil for any other outcome
/// (the lane reported dark, empty, or a store error rather than ranking anything).
private func hitIDs(_ outcome: FloatLaneOutcome) -> [String]? {
    if case let .hits(hits) = outcome { return hits.map(\.itemID) }
    return nil
}

/// Five exact-query documents outrank one live document with no query terms.
/// The live text must not tie the crowd: "live" sorts before "r00" and would
/// otherwise escape the first pool without exercising widening.
private let crowdText = queryText
private let liveID = "live"
private let liveText = "slow green turtle"
/// Exceeds float's limit * 4 first pool at limit 1.
private let crowdCount = 5

/// The identifier of the crowd document at `index`, "r00" through "r04".
private func crowdID(_ index: Int) -> CorpusContentID {
    String(format: "r%02d", index)
}

/// The five crowd documents followed by the live document, in ingest order.
private func crowdDocs() -> [(id: CorpusContentID, text: String)] {
    (0..<crowdCount).map { (id: crowdID($0), text: crowdText) } + [(id: liveID, text: liveText)]
}

@Suite("FloatLaneTombstoneFilter", .serialized, .scratchDirectory)
struct FloatLaneTombstoneFilterTests {

    /// T3, unscoped. A removed document keeps its float rows in the claimed family. No
    /// signal may return it, and the random-indexing signal must still return the survivor.
    // The third document is disjoint from the query, so the shared query has non-zero IDF.
    @Test("float nearest never returns removed content whose rows survive in a shared family")
    func floatNearestExcludesRemovedContent() async throws {
        let fixture = try await makeFixture(abcDocs)
        try await registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: idA, now: now)

        let survivingFloatRows = try await riRows(idA, fixture).filter { $0.vectorIndex == 1 }
        try #require(!survivingFloatRows.isEmpty,
                     "precondition: tombstoned \(idA) keeps its lane-1 float rows in the claimed family")

        try await GlobalTestLock.shared.withSharedLock {
            let perSignal = await fixture.engine.floatNearestPerSignal(query: queryText, limit: 10)
            for signal in perSignal {
                if let ids = hitIDs(signal.outcome) {
                    #expect(!ids.contains(idA),
                            "float signal \(signal.modelID) returns tombstoned \(idA): \(ids)")
                }
            }

            let riSignal = try #require(perSignal.first { $0.modelID == fixture.riModelID },
                                        "precondition: the random-indexing signal is held")
            let riIDs = try #require(hitIDs(riSignal.outcome),
                                     "precondition: the random-indexing float lane answers with hits")
            #expect(riIDs.contains(idB), "float lane dropped the surviving \(idB): \(riIDs)")
        }
    }

    /// T3, scoped. The scoped read takes the candidate set from the caller, so the
    /// tombstone must be dropped from that set before its rows are read.
    @Test("scoped float nearest never returns removed content named in its scope")
    func scopedFloatNearestExcludesRemovedContent() async throws {
        let fixture = try await makeFixture(abcDocs)
        try await registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: idA, now: now)

        try await GlobalTestLock.shared.withSharedLock {
            let scoped = await fixture.engine.floatNearestPerSignalWithDiscrimination(
                query: queryText, queryVectors: [:], limit: 10, within: [idA, idB])
            for signal in scoped {
                if let ids = hitIDs(signal.outcome) {
                    #expect(!ids.contains(idA),
                            "scoped float signal \(signal.modelID) returns tombstoned \(idA): \(ids)")
                }
            }

            let riSignal = try #require(scoped.first { $0.modelID == fixture.riModelID },
                                        "precondition: the random-indexing signal is held")
            let riIDs = try #require(hitIDs(riSignal.outcome),
                                     "precondition: the scoped random-indexing lane answers with hits")
            #expect(riIDs.contains(idB), "scoped float lane dropped the surviving \(idB): \(riIDs)")
        }
    }

    /// T4, float half. Five removed exact-query documents exceed the first four
    /// candidates at limit 1. The lane must widen to return the only live document.
    @Test("float nearest with limit 1 returns the live id when removed ids outnumber the pool")
    func floatNearestLimitOneReturnsLiveContent() async throws {
        let fixture = try await makeFixture(crowdDocs())
        try await registerForeignClaims(fixture)
        for index in 0..<crowdCount {
            try await fixture.engine.removeContent(id: crowdID(index), now: now)
        }

        let survivors = try await riRows(crowdID(0), fixture).filter { $0.vectorIndex == 1 }
        try #require(!survivors.isEmpty,
                     "precondition: removed \(crowdID(0)) keeps its lane-1 float rows")

        try await GlobalTestLock.shared.withSharedLock {
            let perSignal = await fixture.engine.floatNearestPerSignal(query: queryText, limit: 1)
            let slotZero = try #require(perSignal.first, "precondition: the engine holds a float signal")
            let ids = try #require(hitIDs(slotZero.outcome),
                                   "precondition: the slot-0 float lane answers with hits")
            #expect(ids == [liveID], "slot-0 float lane returned \(ids); expected only \(liveID)")
        }
    }
}

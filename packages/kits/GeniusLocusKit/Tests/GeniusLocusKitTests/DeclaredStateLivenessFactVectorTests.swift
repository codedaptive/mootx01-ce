// DeclaredStateLivenessFactVectorTests.swift
//
// Declared-state liveness sweep for spotlight-parse-defects-2, group G6: the kg-fact
// vector lifecycle. A fact's span vectors and its bit 14 (factVectorsIndexed) are
// kept only while the fact is live. The contract is cluster A {0,1,2,3} as live, so
// every other raw in 0..<64 is retired and must lose its rows and its bit.
//
// Two production paths clear bit 14, and the sweep covers both:
//
//   * The duty's retired-fact sweep (`runFactVectorBatch`, public). Its holder
//     selection reads `g_state_cluster >= 16` through the index plus the undeclared
//     raws 4-15 through `undeclaredHolderPredicate`, covering the complement of A.
//   * The writer's retire-race reclaim (`reclaimIfRetiredAfterWrite`, internal). It runs
//     after an inline encode sets bit 14 and reclaims every typed non-Cluster-A row,
//     including undeclared raws that decode to rejected.
//
// Seeding. Each fact is filed by the production `captureKGFact` verb with an encoder
// registered, so the rows and bit 14 are written by the real inline encode. The raw
// under test is then written into the stored row's `adjectiveBitmap` with
// `rowStore.update`, the single-column seed G1, G2, G3 and G12 use. The in-memory
// backend re-materializes the generated `g_state_cluster` column on update, so the
// duty's holder predicates see the new raw.
//
// The writer-race entry is internal because its only production caller is the inline
// encode after a bit 14 write. That race cannot be staged through a public verb
// without a concurrent close or retire, so the test calls the function directly with
// the same arguments `encodeFactVectors` passes.

import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitTestSupport
@testable import SynapseKit
@testable import GeniusLocusKit
@testable import LocusKit

@Suite("G6 kg-fact vector lifecycle state liveness", .serialized)
struct DeclaredStateSweepFactVectorTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)
    /// Model id the registered test encoder writes its span rows under.
    private static let encoderModelID = "declared-state-sweep-encoder-w4"

    /// Deterministic 4-dim encoder for the rows this sweep writes. Mirrors the stub
    /// encoder in FactVectorLifecycleTests, which is private to that file.
    private struct SweepSpanEncoder: SpanEncoder {
        let spec = EncoderModelSpec(
            modelID: DeclaredStateSweepFactVectorTests.encoderModelID, modelVersion: "v1", dim: 4,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "declared-state-sweep",
            windowWords: 4, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
        static func vector(_ text: String) -> [Float] {
            text.lowercased().contains("alpha") ? [1, 0, 0, 0] : [0, 1, 0, 0]
        }
        func encodeQuery(_ text: String) async throws -> [Float] { Self.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map(Self.vector) }
    }

    private func provision() async throws -> (GeniusLocusKit, EstateHandle, VectorStore) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner-declared-state-fact-vectors"),
            params: EstateProvisionParams(
                estateName: "Declared State Fact Vector Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        let store = try #require(await kit.vectorStores[handle])
        await kit.registerSpanEncoder(SweepSpanEncoder(), for: handle)
        return (kit, handle, store)
    }

    /// Files one fact per raw through `captureKGFact` with the encoder registered,
    /// so each fact is paid inline (rows written, bit 14 set), then writes the raw
    /// under test into `adjectiveBitmap`. Returns the fact id per raw.
    private func seed(_ kit: GeniusLocusKit, _ handle: EstateHandle, raws: [Int]) async throws -> [Int: String] {
        // GeniusLocusKit is an actor: its storage registry is read across the isolation boundary.
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        var ids: [Int: String] = [:]
        for raw in raws {
            let id = "g6-fact-\(raw)"
            _ = try await kit.captureKGFact(handle, id: id, subject: "alpha project \(raw)",
                                            predicate: "is owned by", object: "the beta team \(raw)", now: now)
            _ = try await storage.rowStore.update(
                table: "kg_facts",
                values: ["adjectiveBitmap": .bitmap(Int64(raw))],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
            ids[raw] = id
        }
        return ids
    }

    /// Bit 14 and the span-row count for one fact, read through the public store
    /// accessor and the vector store the duty uses.
    private func vectorState(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ store: VectorStore,
                             _ id: String) async throws -> (bit14: Bool, rows: Int) {
        let fact = try #require(try await kit.ensureKGStore(for: handle, now: now).getKGFact(id: id))
        let rows = (try await store.spanVectors(itemIDs: [id], modelID: Self.encoderModelID))[id] ?? []
        return (fact.isFactVectorsIndexed, rows.count)
    }

    /// The raws whose vectors are retired: everything in 0..<64 outside cluster A.
    private static var retired: Set<Int> { Set(0..<64).subtracting(DeclaredStateSweepContract.clusterA) }

    /// Precondition: an active fact keeps its rows and bit 14 through a reclaim call,
    /// and a retired fact at raw 16 loses both. A failure here is a fixture problem,
    /// not a liveness result.
    @Test("G6 precondition: an active fact keeps its vectors and a retired fact at 16 loses them")
    func activeKeepsAndRetiredLoses() async throws {
        let (kit, handle, store) = try await provision()
        let ids = try await seed(kit, handle, raws: [0, 16])

        let activeID = try #require(ids[0])
        let before = try await vectorState(kit, handle, store, activeID)
        #expect(before.bit14 && before.rows > 0, "precondition: raw 0 is filed with its vectors")
        await kit.reclaimIfRetiredAfterWrite(handle, store: store, factID: activeID, now: now)
        let activeAfter = try await vectorState(kit, handle, store, activeID)
        #expect(activeAfter.bit14 && activeAfter.rows > 0, "raw 0 is live: its vectors stay")

        let retiredID = try #require(ids[16])
        await kit.reclaimIfRetiredAfterWrite(handle, store: store, factID: retiredID, now: now)
        let retiredAfter = try await vectorState(kit, handle, store, retiredID)
        #expect(retiredAfter.bit14 == false && retiredAfter.rows == 0, "raw 16 is retired: its vectors are reclaimed")
    }

    /// The writer's retire-race reclaim clears bit 14 for exactly the retired raws
    /// across 0..<64, including undeclared raws that decode to rejected.
    @Test("G6: the write-race reclaim clears bit 14 for exactly the retired raws across 0..<64")
    func writerReclaimClearsExactlyRetired() async throws {
        let (kit, handle, store) = try await provision()
        let ids = try await seed(kit, handle, raws: Array(0..<64))

        var paidBefore = Set<Int>()
        for raw in 0..<64 {
            if try await vectorState(kit, handle, store, try #require(ids[raw])).bit14 { paidBefore.insert(raw) }
        }
        #expect(paidBefore == Set(0..<64), "precondition: every fact is filed with bit 14 set")

        var cleared = Set<Int>()
        var rowsGone = Set<Int>()
        for raw in 0..<64 {
            let id = try #require(ids[raw])
            await kit.reclaimIfRetiredAfterWrite(handle, store: store, factID: id, now: now)
            let state = try await vectorState(kit, handle, store, id)
            if state.bit14 == false { cleared.insert(raw) }
            if state.rows == 0 { rowsGone.insert(raw) }
        }
        #expect(cleared == Self.retired,
                "bit 14 \(DeclaredStateSweepContract.diff(cleared, Self.retired))")
        #expect(rowsGone == Self.retired,
                "span rows \(DeclaredStateSweepContract.diff(rowsGone, Self.retired))")
    }

    /// The duty's retired-fact sweep clears bit 14 and the span rows for exactly the
    /// retired raws (0..<64 minus Cluster A), and leaves both intact for Cluster A.
    /// Runs through the public batch entry with no encoder (the sweep needs none).
    @Test("G6: the retired-fact duty sweep clears bit 14 and span rows for exactly the retired raws (0..<64 minus Cluster A) and retains both for Cluster A")
    func g6DutyFactVectorsRetainedExactlyForClusterA() async throws {
        let (kit, handle, store) = try await provision()
        let ids = try await seed(kit, handle, raws: Array(0..<64))

        var paidBefore = Set<Int>()
        for raw in 0..<64 {
            if try await vectorState(kit, handle, store, try #require(ids[raw])).bit14 { paidBefore.insert(raw) }
        }
        #expect(paidBefore == Set(0..<64), "precondition: every fact is filed with bit 14 set")

        _ = try await kit.runFactVectorBatch(handle: handle, encoder: DrainStubEncoder(), store: store, limit: 1000, now: now)

        var cleared = Set<Int>()
        var rowsGone = Set<Int>()
        for raw in 0..<64 {
            let state = try await vectorState(kit, handle, store, try #require(ids[raw]))
            if state.bit14 == false { cleared.insert(raw) }
            if state.rows == 0 { rowsGone.insert(raw) }
        }
        #expect(cleared == Self.retired,
                "bit 14 \(DeclaredStateSweepContract.diff(cleared, Self.retired))")
        #expect(rowsGone == Self.retired,
                "span rows \(DeclaredStateSweepContract.diff(rowsGone, Self.retired))")
    }
}

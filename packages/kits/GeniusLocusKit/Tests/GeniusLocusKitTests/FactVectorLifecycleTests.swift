// FactVectorLifecycleTests.swift
//
// A kg-fact's two span vectors over its life (FactVectorEncode.swift):
// filed owed or paid inline, paid by the span-encode duty, deleted on
// retirement (by the verb, or by the duty's sweep when a retirement could
// not reach the vector store, including after an encoder switch), and owed
// again after an encoder activation. The duty's fact batch moves past a fact
// that keeps failing, and its retired-fact sweep moves past a holder whose
// delete keeps failing; the deferred import tail pays owed facts on both
// early exits (nothing missing, and no Corpus) through a detached pass the
// kit keeps a handle on and reports as a derived rebuild; a fact retired
// between the debt read and the write leaves no rows; a holder whose
// encoder lanes cannot be read (registry unreadable, no lane known, or the
// estate's storage gone) keeps its rows and its bit 14; a close that lands
// while the pass waits on its batch or per-fact encode leaves no row written
// after it; a duty batch cancelled before its first write leaves its cursor
// where it was; a close and reopen during a duty batch leaves the reopened
// estate no cursor and none of its debt paid; a close and reopen during a
// fact's row write leaves no bit set; one during a fact's bit 14 write runs
// no reclaim after it, and a retire on the reopened estate is what sets the
// bit. The `facts.vectors` drain lane reports the debt. Plus the two edges of
// `factsNearest` that need an encoder: a `.text` probe is encoded with
// `encodeQuery`, and without an encoder a `.text` probe reads nothing.
//
// This file declares the suite with the encoders and helpers its cases share;
// the cases are in the FactVectorLifecycleTests+*.swift extensions, and the
// held-vectors storage decorator in HeldVectorsStorage.swift.

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

@Suite("Fact vectors — filing, duty, retirement, activation", .serialized)
struct FactVectorLifecycleTests {

    static let modelID = "stub-fact-encoder-w4"
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    /// Deterministic 4-dim encoder: a text that mentions "alpha" points
    /// along axis 0, anything else along axis 1. Queries use the same rule.
    struct StubEncoder: SpanEncoder {
        let spec = EncoderModelSpec(
            modelID: FactVectorLifecycleTests.modelID, modelVersion: "v1", dim: 4,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "stub",
            windowWords: 4, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
        static func vector(_ text: String) -> [Float] {
            text.lowercased().contains("alpha") ? [1, 0, 0, 0] : [0, 1, 0, 0]
        }
        func encodeQuery(_ text: String) async throws -> [Float] { Self.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map(Self.vector) }
    }

    /// A one-shot gate: `wait()` suspends until `open()` is called.
    /// `arrived()` suspends until a first caller has reached `wait()`, so a
    /// test can act while the gated work is known to be held.
    actor Gate {
        private var isOpen = false
        private var hasArrival = false
        private var waiters: [CheckedContinuation<Void, Never>] = []
        private var arrivalWaiters: [CheckedContinuation<Void, Never>] = []
        func wait() async {
            if !hasArrival {
                hasArrival = true
                arrivalWaiters.forEach { $0.resume() }
                arrivalWaiters = []
            }
            if isOpen { return }
            await withCheckedContinuation { waiters.append($0) }
        }
        func arrived() async {
            if hasArrival { return }
            await withCheckedContinuation { arrivalWaiters.append($0) }
        }
        func open() {
            isOpen = true
            waiters.forEach { $0.resume() }
            waiters = []
        }
    }

    /// The stub encoder, held at `encodeSpans` until its gate opens, so a
    /// test can observe the detached fact pass while it runs.
    struct GatedEncoder: SpanEncoder {
        let gate: Gate
        let spec = StubEncoder().spec
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            await gate.wait()
            return spans.map(StubEncoder.vector)
        }
    }

    func provision() async throws -> (GeniusLocusKit, EstateHandle, VectorStore) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner-fact-vectors"),
            params: EstateProvisionParams(
                estateName: "Fact Vector Lifecycle Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        let store = try #require(await kit.vectorStores[handle])
        return (kit, handle, store)
    }

    func rows(_ store: VectorStore, _ factID: String, model: String = modelID) async throws -> [SpanVectorRow] {
        (try await store.spanVectors(itemIDs: [factID], modelID: model))[factID] ?? []
    }

    func factLane(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> DrainStatus {
        try #require(try await kit.drainStatuses(handle, now: Self.now).first { $0.name == DrainStatus.factVectorsName })
    }

    func file(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ id: String,
              subject: String = "alpha project", object: String = "the beta team") async throws {
        _ = try await kit.captureKGFact(handle, id: id, subject: subject, predicate: "is owned by",
                                        object: object, now: Self.now)
    }

    @Test("a fact filed with no encoder owes two vectors until the duty runs with an encoder")
    func filedWithoutEncoderIsOwedThenPaidByTheDuty() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        try await file(kit, handle, "fact-owed")

        let owed = try await factLane(kit, handle)
        #expect(owed.pending == 1 && owed.inFlight == 0)
        #expect(owed.detail == "encoder not loaded")
        #expect(try await rows(store, "fact-owed").isEmpty)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactVectorDebt() == 1)

        let encoder = StubEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        let paid = try await kit.runSpanEncodeBatch(
            handle: handle, encoder: encoder, store: store, now: Self.now)
        #expect(paid >= 1)

        let lane = try await factLane(kit, handle)
        #expect(lane.pending == 0)
        let written = try await rows(store, "fact-owed")
        #expect(written.map(\.index) == [0, 1], "exactly two rows: subject half 0, body half 1")
        #expect(written.map(\.int8) == [[127, 0, 0, 0], [0, 127, 0, 0]],
                "subject 'alpha project' and body 'is owned by the beta team', each one whole span")
        #expect(written.map(\.endWord) == [2, 6], "end word = word count of each half's text")
        #expect(written.allSatisfy { $0.startWord == 0 && $0.contentVersion == "" },
                "the content-version slot carries the source drawer id (unanchored: empty)")
        let fact = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "fact-owed"))
        #expect(fact.isFactVectorsIndexed)
    }

    /// A GLK estate provisioned over storage the test keeps, so it can be
    /// closed and reopened by the same handle.
    func provisionReopenable(_ owner: OwnerCredentials) async throws
        -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner,
            params: EstateProvisionParams(
                estateName: "Fact Vector Reopen Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        return (kit, handle, storage)
    }
}

// FactVectorLifecycleTests+DebtAndReads.swift
//
// FactVectorLifecycleTests: a retire between the debt read and the write, debt after activation
// and reindex, and the factsMatchingText and factsNearest reads (suite declared in FactVectorLifecycleTests.swift).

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

extension FactVectorLifecycleTests {
    /// The stub encoder, except that the call encoding `factSubject` (the
    /// fact's subject half) retires `factID` through the kit's retire verb
    /// before returning: a retire that lands between the debt read and the
    /// write, run to completion (withdraw, delete, bit clear) while the write
    /// is suspended on the encoder. Drawer spans never carry the subject, so
    /// the duty's drawer batch passes through untouched.
    private struct RetiringEncoder: SpanEncoder {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let factID: String
        let factSubject: String
        let spec = StubEncoder().spec
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            if spans.contains(factSubject),
               let fact = try await kit.ensureKGStore(for: handle, now: FactVectorLifecycleTests.now).getKGFact(id: factID),
               fact.adjectiveBitmap & 0x3F < 16 {
                try await kit.retireKGFact(handle, rowID: factID, changedBy: "test",
                                           now: FactVectorLifecycleTests.now)
            }
            return spans.map(StubEncoder.vector)
        }
    }

    @Test("a fact retired between the debt read and the write leaves no rows")
    func retireBetweenDebtReadAndWriteLeavesNoRows() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        try await file(kit, handle, "fact-raced", subject: "raced subject")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactVectorDebt() == 1)

        // The batch reads the fact as owed, then suspends in the encoder,
        // which runs the whole retire verb before handing back the vectors.
        let encoder = RetiringEncoder(kit: kit, handle: handle, factID: "fact-raced",
                                      factSubject: "raced subject")
        // Registered after filing (so filing leaves the fact owed): the
        // registered encoder is one of the lanes every delete walks.
        await kit.registerSpanEncoder(encoder, for: handle)
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: encoder, store: store, now: Self.now)

        // The guard: the writer re-reads the fact after its write and deletes
        // the rows of a fact that retired meanwhile. Without that re-read the
        // rows written after the verb's delete would still be here.
        #expect(try await rows(store, "fact-raced").isEmpty,
                "the writer deletes the rows it wrote for a fact retired during its encode")
        let retired = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "fact-raced"))
        #expect(retired.adjectiveBitmap & 0x3F >= 16, "precondition: the fact is retired")

        // And the sweep finds nothing left to do.
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(), store: store, now: Self.now)
        #expect(try await rows(store, "fact-raced").isEmpty)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }

    @Test("activating a new encoder model puts every fact back in debt")
    func activationPutsFactsBackInDebt() async throws {
        let (kit, handle, _) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-1")
        try await file(kit, handle, "fact-2", subject: "gamma", object: "delta")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactVectorDebt() == 0)

        let storage = try #require(await kit.storages[handle])
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(EncoderModelRow(
            modelID: "next-model-w4", modelVersion: "v2", dim: 4, queryPrefix: "", docPrefix: "",
            pooling: .mean, tokenizerHash: "next", windowWords: 4, overlapDivisor: 2,
            maxSpans: 4, maxSequence: 256))
        try await registry.activate(modelID: "next-model-w4")

        #expect(try await estate.countFactVectorDebt() == 2)
        #expect(try await factLane(kit, handle).pending == 2)
    }

    @Test("reindexMissing pays every owed fact")
    func reindexPaysOwedFacts() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        try await file(kit, handle, "fact-r1")
        try await file(kit, handle, "fact-r2", subject: "gamma", object: "delta")
        await kit.registerSpanEncoder(StubEncoder(), for: handle)

        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)

        #expect(try await rows(store, "fact-r1").count == 2)
        #expect(try await rows(store, "fact-r2").count == 2)
        #expect(try await factLane(kit, handle).pending == 0)
    }

    @Test("factsMatchingText finds a fact with no search projection by its subject alone")
    func lexicalFallbackIsTheWholeFact() async throws {
        let (kit, handle, _) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        // Filed by hand: no extraction metadata, so the search projection is
        // empty and the read indexes the whole fact in its place.
        try await file(kit, handle, "fact-subject")
        try await file(kit, handle, "fact-other", subject: "gamma", object: "delta")
        let hits = try await kit.factsMatchingText(handle, text: "alpha project", limit: 5)
        #expect(hits.map(\.factID) == ["fact-subject"],
                "a query naming only the subject reaches the fact without an encoder")
    }

    @Test("factsNearest encodes a .text probe with encodeQuery; with no encoder a .text probe reads nothing")
    func nearestTextProbe() async throws {
        let (kit, handle, _) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        try await file(kit, handle, "fact-alpha")
        try await file(kit, handle, "fact-gamma", subject: "gamma", object: "delta")
        #expect(try await kit.factsNearest(handle, probe: .text("alpha"), limit: 5).isEmpty)

        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(),
                                             store: try #require(await kit.vectorStores[handle]), now: Self.now)
        let hits = try await kit.factsNearest(handle, probe: .text("alpha"), limit: 5)
        // Probe [1,0,0,0]. fact-alpha's subject half is quantised [127,0,0,0]
        // at scale 1/127; fact-gamma's halves both point along axis 1.
        #expect(hits.map(\.factID) == ["fact-alpha", "fact-gamma"])
        #expect(hits.map(\.half) == [.subject, .subject])
        #expect(hits.first?.score == SpanRerankStage.dotQuery([1, 0, 0, 0], q: [127, 0, 0, 0], scale: Float(1) / 127))
        #expect(hits.last?.score == 0)
        #expect(try await kit.factsNearest(handle, probe: .text("alpha"), limit: 0).isEmpty)
    }
}

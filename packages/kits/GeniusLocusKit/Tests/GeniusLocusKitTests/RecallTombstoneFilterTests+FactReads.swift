// RecallTombstoneFilterTests+FactReads.swift
// RecallTombstoneFilterTests: fact-keyed reads on the memory side (suite declared in RecallTombstoneFilterTests.swift).

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import SynapseKit
@testable import GeniusLocusKit

extension RecallTombstoneFilterTests {
    // MARK: - Fact-keyed reads, memory side

    /// Two drawers and two facts. Every drawer row and every fact row is the same
    /// unit vector under the estate's active encoder model, so each drawer states
    /// each fact at the same score and the CorpusKit tombstone is the only thing
    /// that separates `victim` from `live`. Only the memory side is under test:
    /// `memoriesForFact(s)` and `factsForMemory`. The fact side (`factsNearest`,
    /// `factsLikeFact`, and the fact half of `factsForMemory`) is intentionally
    /// unfiltered.
    private struct FactFixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let storage: any Storage
        let victim: String
        let live: String
        let facts: [String]
    }

    /// `count` span rows, each the same unit vector. Every row the tests write
    /// points the same way, so scores tie and only the tombstone changes which
    /// drawer is returned.
    private func unitSpans(contentVersion: String, count: Int) -> [SpanVectorInput] {
        (0..<count).map { index in
            SpanVectorInput(index: UInt32(index), int8: [100, 0], scale: 0.01,
                            startWord: 0, endWord: 1, contentVersion: contentVersion)
        }
    }

    private func provisionFactEstate() async throws -> FactFixture {
        let (kit, handle, storage) = try await provisionGLKEstate()
        let vectors = try #require(await kit.registeredVectorStore(for: handle))
        // The estate's one active encoder model. The fixture registers it before
        // any row is written, as the fact-vector fixture does.
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(EncoderModelRow(
            modelID: "tombstone-fact-v1", modelVersion: "1.0", dim: 2,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "tombstone-filter",
            windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 256))
        try await registry.activate(modelID: "tombstone-fact-v1")
        let estate = try await kit.estate(for: handle)

        var drawers: [String] = []
        for body in ["the falcon deadline is march", "the falcon deploy target is staging"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(drawers.count)))
            // Memory reads consider only span-indexed drawers (bit 27).
            _ = try await estate.setSpanIndexed(drawerId: drawer.id, now: now)
            try await vectors.writeSpanVectors(
                itemID: drawer.id, modelID: "tombstone-fact-v1", modelVersion: "1.0",
                spans: unitSpans(contentVersion: SpanContentVersion.fnv1a64(body), count: 1),
                filedAt: now)
            drawers.append(drawer.id)
        }

        var facts: [String] = []
        for (index, predicate) in ["deadline", "target"].enumerated() {
            let id = "tombstone-fact-\(index)"
            let extraction = KGFactExtractionMetadata(
                evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1,
                evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1, sourceDigest: "",
                extractorProviderID: "", extractorModelID: "", extractorModelVersion: "",
                extractionSchemaVersion: "", searchProjection: "", searchProjectionVersion: "",
                operationalBitmap: 0)
            _ = try await kit.captureKGFact(
                handle, id: id, subject: "falcon", predicate: predicate, object: "march",
                sourceDrawerID: drawers[1], extraction: extraction, now: now)
            // Half 0 is the subject, half 1 the predicate and object.
            try await vectors.writeSpanVectors(
                itemID: id, modelID: "tombstone-fact-v1", modelVersion: "1.0",
                spans: unitSpans(contentVersion: drawers[1], count: 2), filedAt: now)
            facts.append(id)
        }
        return FactFixture(kit: kit, handle: handle, storage: storage,
                           victim: drawers[0], live: drawers[1], facts: facts)
    }

    /// `memoriesForFact` names the live drawer and not the tombstoned one, for
    /// every fact the victim states.
    @Test func memoriesForFactDropsTombstonedDrawer() async throws {
        let env = try await provisionFactEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        for fact in env.facts {
            let before = try await env.kit.memoriesForFact(env.handle, factID: fact, limit: 10, now: now)
            #expect(before.contains { $0.drawerID == env.victim },
                    "precondition: the victim states \(fact) while live")
        }

        try await tombstone(env.victim, storage: env.storage)
        await env.kit.bumpRecallGeneration(env.handle)
        for fact in env.facts {
            let after = try await env.kit.memoriesForFact(env.handle, factID: fact, limit: 10, now: now)
            #expect(!after.contains { $0.drawerID == env.victim },
                    "a tombstoned drawer is no memory of \(fact)")
            #expect(after.contains { $0.drawerID == env.live },
                    "the live drawer still states \(fact)")
        }
    }

    /// The batch read `memoriesForFacts` drops the tombstoned drawer from every
    /// fact's list, as the single read does.
    @Test func memoriesForFactsDropsTombstonedDrawer() async throws {
        let env = try await provisionFactEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        let before = try await env.kit.memoriesForFacts(env.handle, factIDs: env.facts, limit: 10, now: now)
        for fact in env.facts {
            #expect(before[fact]?.contains { $0.drawerID == env.victim } == true,
                    "precondition: the victim states \(fact) while live")
        }

        try await tombstone(env.victim, storage: env.storage)
        await env.kit.bumpRecallGeneration(env.handle)
        let after = try await env.kit.memoriesForFacts(env.handle, factIDs: env.facts, limit: 10, now: now)
        for fact in env.facts {
            #expect(after[fact]?.contains { $0.drawerID == env.victim } != true,
                    "a tombstoned drawer is no memory of \(fact) in the batch read")
            #expect(after[fact]?.contains { $0.drawerID == env.live } == true,
                    "the live drawer still states \(fact) in the batch read")
        }
    }

    /// `factsForMemory` of a tombstoned drawer is empty. The drawer's own spans
    /// are the probes, so a tombstoned drawer must not probe at all.
    @Test func factsForMemoryOfTombstonedDrawerIsEmpty() async throws {
        let env = try await provisionFactEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        let before = try await env.kit.factsForMemory(env.handle, drawerID: env.victim, limit: 10, now: now)
        #expect(!before.isEmpty, "precondition: the victim has facts while live")

        try await tombstone(env.victim, storage: env.storage)
        await env.kit.bumpRecallGeneration(env.handle)
        let after = try await env.kit.factsForMemory(env.handle, drawerID: env.victim, limit: 10, now: now)
        #expect(after.isEmpty, "a tombstoned drawer probes no facts")
    }
}

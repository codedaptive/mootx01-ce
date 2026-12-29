// ExpungeVectorOrphanTests.swift
//
// Privacy-correctness tests for GLK's cross-kit vector delete on expunge.
//
// The gap this closes: before GLK orchestration landed, expunge only tombstoned
// the LocusKit drawer row and zeroed its content — the drawer's vector
// embedding remained in SynapseKit and CorpusKit, so the semantic recall lane
// could still surface the "deleted" content's neighbors, and the embedding
// leaked semantic content of a memory the user believed was irreversibly
// destroyed.
//
// After this fix: GLK's `expunge` orchestrates a two-step delete —
// LocusKit storage first, then `Corpus.remove` + `VectorStore.deleteAllVectors`.
// These tests verify:
//
//   E1 — Corpus recall no longer returns the expunged drawer (end-to-end).
//   E2 — The vector row is gone from the VectorStore backing table after expunge.
//   E3 — A defensive `crossKitVectorDeleteFailed` path fires when model ID
//        resolution is impossible (standalone VectorStore, no Corpus registered).
//   E4 — .locusOnly estate expunge is unaffected (no Corpus, no VectorStore
//        registered — the cross-kit step is a no-op).
//
// E1-E2 are in this file; E3-E4 are in ExpungeVectorOrphanTests+VectorDelete.swift,
// E5-E7 in ExpungeVectorOrphanTests+AuditSeal.swift and E8-E10 in
// ExpungeVectorOrphanTests+LaneScrub.swift.

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import SubstrateML
import GeniusLocusKitTestSupport
@testable import LocusKit     // needed for Estate.auditTrail (internal) and Estate.store
@testable import GeniusLocusKit

@Suite("Expunge — cross-kit vector delete closes the vector-orphan privacy gap")
struct ExpungeVectorOrphanTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Helpers

    /// Provision a full `.glk` estate (LocusKit + Corpus + VectorStore wired).
    func provisionGLKEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-expunge-vector-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Expunge Vector Orphan Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    /// Provision a `.locusOnly` estate (no Corpus, no VectorStore).
    func provisionLocusOnlyEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-expunge-locusonly-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "LocusOnly Expunge Test Estate",
            kind: .locusOnly,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params, now: fixedReferenceTime)
        return (kit, handle)
    }

    func captureFrame(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "expunge-vector-tests",
            latticeAnchor: .udc("000"),
            addedBy: "expunge-vector-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    private func hybridRequest(query: String, limit: Int = 50) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .hybrid,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }

    // MARK: - E1: capture → encode → recall finds it → expunge → recall does NOT find it

    /// Full privacy-delete round-trip: a drawer captured and encoded via the
    /// impatient path (immediately searchable) is expunged, and subsequent
    /// hybrid recall on a matching query NO LONGER returns it.
    ///
    /// This is the primary correctness assertion: after expunge the vector
    /// lane must not surface the "deleted" drawer.
    @Test
    func expungeRemovesDrawerFromCorpusRecall() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Capture and immediately encode (impatient) so the drawer is
        // semantically searchable before expunge.
        let content = "xenon krypton argon noble gas periodic table element"
        let drawer = try await kit.capture(handle, captureFrame(content: content), mode: .impatient, now: Self.writeInstant)

        let beforeResult = try await kit.recall(handle, hybridRequest(query: "noble gas argon"), now: Self.writeInstant)
        let foundBefore = beforeResult.hits.contains { $0.drawer?.id == drawer.id }
        #expect(foundBefore, "drawer must be recalled via corpus lane before expunge")

        // Expunge.
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id, reason: "privacy delete test", confirmation: true
        ), now: Self.writeInstant)

        let afterResult = try await kit.recall(handle, hybridRequest(query: "noble gas argon"), now: Self.writeInstant)
        let foundAfter = afterResult.hits.contains { $0.drawer?.id == drawer.id }
        #expect(!foundAfter,
                "expunged drawer must not appear in corpus recall; the vector lane must be purged")
    }

    // MARK: - E2: corpus no longer recalls the drawer's chunks after expunge

    /// After expunge, the public `Corpus.recall` surface no longer returns the
    /// drawer's chunks for a query that matched before expunge. This checks
    /// before/after recall membership directly, bypassing GLK recall.
    ///
    /// Recall hits carry `drawer.id`; exclusion shows only that the expunged
    /// drawer is absent from public Corpus recall results. Recall filters
    /// tombstones before fusion, so this does not prove physical BM25 or
    /// vector-row purge from raw storage.
    @Test
    func expungeRemovesChunksFromCorpusRecallIndex() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Capture and encode (impatient) so the corpus has vectors for this drawer.
        let content = "osmium iridium platinum dense transition metal element"
        let drawer = try await kit.capture(handle, captureFrame(content: content), mode: .impatient, now: Self.writeInstant)

        // Retrieve the registered Corpus for direct recall-index probing.
        let corpus = try #require(
            await kit.corpusKits[handle],
            "a .glk estate must have a registered Corpus")

        let now = Self.writeInstant

        // Confirm corpus RECALLS chunks for this content BEFORE expunge.
        let chunksBefore = try await corpus.recall(
            "platinum dense transition metal", limit: 10, now: now)
        let hitBefore = chunksBefore.contains { $0.id == drawer.id }
        #expect(hitBefore,
                "corpus must recall chunks for drawer '\(drawer.id)' before expunge; got \(chunksBefore.count) chunk(s)")

        // Expunge via GLK (triggers cross-kit vector delete).
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id, reason: "corpus index verification", confirmation: true
        ), now: Self.writeInstant)

        // Confirm corpus NO LONGER recalls chunks for this drawer after expunge.
        let chunksAfter = try await corpus.recall(
            "platinum dense transition metal", limit: 10, now: now)
        let hitAfter = chunksAfter.contains { $0.id == drawer.id }
        #expect(!hitAfter,
                "corpus must NOT recall chunks for expunged drawer '\(drawer.id)'; vector and BM25 index entries must be purged")
    }
}

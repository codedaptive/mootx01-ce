// ContradictionHuntTests+CeilingLanesAndWatermark.swift
// ContradictionHuntTests: the sensitivity ceiling, guards, corpus and chest lanes, and the watermark (suite declared in ContradictionHuntTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import CorpusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension ContradictionHuntTests {

    @Test("restricted and secret candidates are excluded by the default hunt sensitivity ceiling")
    func protectedCandidatesAreExcludedByDefaultCeiling() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let normal = try await kit.capture(
            handle,
            captureFrame(content: "Bob lives in Paris", room: "study"), now: Self.t0)
        let secret = try await kit.capture(
            handle,
            captureFrame(
                content: "Bob does not live in Paris SECRET-DO-NOT-ECHO",
                room: "study",
                sensitivity: .secret), now: Self.t0.addingTimeInterval(1))

        for drawer in [normal, secret] {
            try await vectorStore.addVector(
                itemID: drawer.id, engram: near, modelID: Self.modelID,
                modelVersion: "1.0", filedAt: Self.t0)
        }

        let report = try await kit.huntContradictions(in: handle, now: Self.t0)

        #expect(report.proposed.isEmpty)
        #expect(report.borderline.isEmpty)
        #expect(report.pairsScreened == 0)
    }

    @Test("unrelated content proposes nothing; missing vector store is reported")
    func guards() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        try await plant(
            "the deploy pipeline is green",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "quarterly budget review notes",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(report.proposed.isEmpty)
        #expect(report.borderline.isEmpty)
        #expect(report.pairsScreened == 1)

        // A kit with no registered VectorStore reports the gap honestly.
        let bare = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hunt-tests-bare")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let bareHandle = try await bare.open(storage: storage, owner: owner, now: Self.t0)
        let bareReport = try await bare.huntContradictions(in: bareHandle, now: Self.t0)
        #expect(!bareReport.vectorStoreAvailable)
    }

    @Test("corpus lane finds contradictions: drawer-keyed rows map to drawer pairs")
    func corpusLaneFindsContradictions() async throws {
        // Production estates hold drawer-keyed corpus rows: EstateLifecycle
        // registers corpus.sharedVectorStore and each drawer is indexed under
        // its own Drawer ID in the corpus's model namespace. This test's provider
        // has its own model ID, so its rows sit outside lane 1's "minilm-v6"
        // namespace and the corpus lane finds the pair from its BM25 hits.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hunt-tests-corpus")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)

        // Token-bag provider: sums a per-token deterministic vector, so
        // sentences sharing most tokens land near each other in engram
        // space, a property the corpus's vector rows need for kNN (the hunt's
        // corpus lane is BM25). Production's distributional ensemble provides
        // it; the default `.deterministic` whole-text hash does not, and would
        // leave every distinct sentence ~128 bits apart.
        let tokenBag: @Sendable (String) async throws -> [Float] = { text in
            var acc = [Float](repeating: 0, count: 32)
            let tokens = text.lowercased().split(
                whereSeparator: { !$0.isLetter && !$0.isNumber })
            for token in tokens {
                var h: UInt64 = 14_695_981_039_346_656_037
                for byte in token.utf8 {
                    h = (h ^ UInt64(byte)) &* 1_099_511_628_211
                }
                for i in 0..<32 {
                    h = h &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
                    acc[i] += (Float(h >> 40) / Float(1 << 24)) * 2 - 1
                }
            }
            return acc
        }
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "hunt-token-bag-v1", modelVersion: "1.0",
            projectionSeed: 0xC0FF_EE00, inference: tokenBag)
        let corpus = try await attachedCorpus(kit, handle, models: [.randomIndexing(provider: provider)])
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(corpus.sharedVectorStore, for: handle)

        let a = try await kit.capture(
            handle, captureFrame(content: "the api timeout is 30 seconds", room: "study"), now: Self.t0)
        let b = try await kit.capture(
            handle, captureFrame(content: "the api timeout is 90 seconds", room: "study"), now: Self.t0.addingTimeInterval(1))
        let filler = try await kit.capture(
            handle, captureFrame(content: "grocery list apples and oranges", room: "study"), now: Self.t0.addingTimeInterval(2))
        for drawer in [a, b, filler] {
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }

        let report = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(report.vectorStoreAvailable)
        #expect(report.proposed.count == 1)
        let proposal = try #require(report.proposed.first)
        #expect(proposal.cueKind == "value_divergence")
        #expect(Set([proposal.sourceDrawerID, proposal.targetDrawerID]) == Set([a.id, b.id]))
    }

    @Test("ADR-027 D2: chest_contradiction_candidates pairs a probe with its container-mates")
    func chestLanePairsContainerMates() async throws {
        // The production shape: one corpus, its shared vector store, drawer-
        // keyed rows. Three drawers in one room; the BM25 lane pairs only the
        // two that share terms. With the chest lane on, every drawer of the
        // container is a candidate, so all three pairs are screened; the
        // proposal set is unchanged because the screen still decides.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hunt-tests-chest-lane")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(corpus.sharedVectorStore, for: handle)

        let a = try await kit.capture(
            handle, captureFrame(content: "the api timeout is 30 seconds", room: "study"), now: Self.t0)
        let b = try await kit.capture(
            handle, captureFrame(content: "the api timeout is 90 seconds", room: "study"), now: Self.t0.addingTimeInterval(1))
        let filler = try await kit.capture(
            handle, captureFrame(content: "grocery list apples and oranges", room: "study"), now: Self.t0.addingTimeInterval(2))
        for drawer in [a, b, filler] {
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }

        let off = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(off.vectorStoreAvailable)
        #expect(off.pairsScreened == 1, "the lexical lane pairs only the two timeout drawers")

        try await kit.provisionPreference(.chestContradictionCandidates, .on, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let on = try await kit.huntContradictions(in: handle, now: Self.t0 + 1)
        // Three pairs in the container: the settled timeout pair is
        // deduplicated, the two filler pairs the lexical lane never surfaced
        // are screened.
        #expect(on.deduplicated == 1, "the timeout pair was settled by the first pass")
        #expect(on.pairsScreened == 2, "the container-mate pairs are screened")
        #expect(on.proposed.isEmpty)
    }

    @Test("watermark skips pairs where both sides predate filedAfter")
    func watermarkSkipsOldPairs() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        try await plant(
            "the api timeout is 30 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "the api timeout is 90 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)

        // Watermark in the future of both captures: nothing is new enough.
        let report = try await kit.huntContradictions(
            in: handle,
            filedAfter: Date(timeIntervalSinceNow: 3600),
            now: Self.t0)
        #expect(report.proposed.isEmpty)
        #expect(report.pairsScreened == 0)
    }
}

// VectorSimilaritySignalProximityTests.swift
// RAG wiring suite 2: VectorSimilaritySignal emits AssociateFrames for vectors in real proximity.

import Testing
import Foundation
import SubstrateTypes
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// Engram is a typealias for Fingerprint256 in EngramLib. Importing
// SubstrateTypes gives us Fingerprint256; we locally alias it to Engram
// so the test code reads consistently with the VectorStore API vocabulary.
private typealias Engram = Fingerprint256

// MARK: - Suite 2: VectorSimilaritySignal real proximity

@Suite("VectorSimilaritySignal real proximity detection")
struct VectorSimilaritySignalProximityTests {

    private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// Open one estate through GeniusLocusKit and return the kit, handle,
    /// and a populated VectorStore. Three drawer IDs have similar vectors
    /// (small Hamming distance from each other) so the signal detects them
    /// as proximity pairs on the first fire.
    private func openEstateWithProximityVectors() async throws
        -> (GeniusLocusKit, EstateHandle, VectorStore)
    {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-rag-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)

        // Build a VectorStore on a separate in-memory storage.
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await vsStorage.open(schema: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)

        // File two vectors whose Engrams are identical (Hamming distance 0).
        // Distance 0 is well within the default proximity threshold of 64.
        let closeEngram = Engram.zero

        try await vectorStore.addVector(
            itemID: "drawer-A",
            engram: closeEngram,
            modelID: "test-v1",
            modelVersion: "1.0",
            filedAt: t0)

        try await vectorStore.addVector(
            itemID: "drawer-B",
            engram: closeEngram,
            modelID: "test-v1",
            modelVersion: "1.0",
            filedAt: t0)

        return (kit, handle, vectorStore)
    }

    // MARK: - T5: signal emits AssociateFrame for vectors in proximity

    @Test
    func signalEmitsRealAssociateFramesForVectorsInProximity() async throws {
        let (kit, handle, vectorStore) = try await openEstateWithProximityVectors()

        let spec = VectorSimilaritySignal.spec(
            vectorStore: vectorStore,
            modelID: "test-v1",
            proximityThreshold: 64)

        let signalID = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(
            in: handle,
            now: t0.addingTimeInterval(VectorSimilaritySignal.defaultCadenceSeconds + 1))

        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(
            reports.first(where: { $0.signalID == signalID }),
            "signal must appear in status after tick")

        // Two identical vectors → one candidate pair → 1 associate + 1 diagnostic.
        #expect(report.emissionCount >= 2,
            "signal must emit at least one AssociateFrame plus a diagnostic")

        let associateCount = report.recentOutcomes.filter { outcome in
            switch outcome {
            case .routed(let v), .routedButVerbStubbed(let v): return v == "associate"
            case .routeFailed(let v, _): return v == "associate"
            default: return false
            }
        }.count
        #expect(associateCount >= 1,
            "signal must emit at least one AssociateFrame for vectors in proximity")

        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "vector_similarity.scan.summary")
    }

    // MARK: - T6: signal does not emit AssociateFrames for distant vectors

    @Test
    func signalDoesNotEmitAssociatesForVectorsBeyondThreshold() async throws {
        // Build a VectorStore where two vectors have maximum Hamming
        // distance. Engram.zero and Engram.allOnes are at distance 256.
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await vsStorage.open(schema: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)

        // Create the maximum-distance engram: all bits set.
        let zeroEngram = Engram.zero
        // Engram with all bits set — maximum distance (256) from zero.
        let maxEngram = Engram(
            block0: UInt64.max, block1: UInt64.max,
            block2: UInt64.max, block3: UInt64.max)

        try await vectorStore.addVector(
            itemID: "far-A", engram: zeroEngram,
            modelID: "test-v1", modelVersion: "1.0", filedAt: t0)
        try await vectorStore.addVector(
            itemID: "far-B", engram: maxEngram,
            modelID: "test-v1", modelVersion: "1.0", filedAt: t0)

        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-far-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)

        // Use default threshold (64) — far-A and far-B are at distance 256.
        let spec = VectorSimilaritySignal.spec(
            vectorStore: vectorStore,
            modelID: "test-v1")

        let signalID = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(
            in: handle,
            now: t0.addingTimeInterval(VectorSimilaritySignal.defaultCadenceSeconds + 1))

        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(reports.first(where: { $0.signalID == signalID }))

        // Pair is beyond threshold (256 > 64) → 0 associates + 1 diagnostic only.
        #expect(report.emissionCount == 1,
            "vectors beyond proximity threshold must produce only the diagnostic")
        let associateCount = report.recentOutcomes.filter { outcome in
            switch outcome {
            case .routed(let v), .routedButVerbStubbed(let v): return v == "associate"
            case .routeFailed(let v, _): return v == "associate"
            default: return false
            }
        }.count
        #expect(associateCount == 0,
            "no AssociateFrames expected for vectors beyond the threshold")
    }

    // MARK: - T7: corpus lane — Drawer-keyed production rows associate Drawers

    /// The estate lifecycle registers CorpusKit's shared VectorStore and the
    /// encode pipeline keys every row directly by Drawer ID. This test proves
    /// corpus-lane mining emits associations with those canonical identities.
    @Test
    func corpusLaneEmitsDrawerLevelAssociations() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-corpus-lane")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)

        // Token-bag provider: sums a per-token deterministic vector so
        // sentences sharing most tokens land near each other in engram
        // space — the semantic property production's distributional
        // ensemble provides (the whole-text `.deterministic` hash does not).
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
            modelID: "assoc-token-bag-v1", modelVersion: "1.0",
            projectionSeed: 0xC0FF_EE01, inference: tokenBag)
        let corpus = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: provider)])

        // Two near-identical drawers + one far filler, ingested the way the
        // encode pipeline does: one row per Drawer under the corpus model.
        let frameA = CaptureFrame(
            content: "the api timeout is 30 seconds", channel: .typed,
            room: "study", latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "corpus-lane-test", embeddingModelID: "assoc-token-bag-v1")
        var frameB = frameA
        frameB.content = "the api timeout is 90 seconds"
        var frameC = frameA
        frameC.content = "grocery list apples and oranges"
        let a = try await kit.capture(handle, frameA, now: t0)
        let b = try await kit.capture(handle, frameB, now: t0.addingTimeInterval(1))
        let c = try await kit.capture(handle, frameC, now: t0.addingTimeInterval(2))
        for drawer in [a, b, c] {
            try await corpus.ingest(drawer.content, contentID: drawer.id, now: t0)
        }

        // "test-v1" matches no corpus row — the drawer-keyed lane is empty
        // by construction; only the corpus lane can find the pair.
        let spec = VectorSimilaritySignal.spec(
            vectorStore: await corpus.sharedVectorStore,
            modelID: "test-v1",
            corpus: corpus)
        let signalID = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(
            in: handle,
            now: t0.addingTimeInterval(VectorSimilaritySignal.defaultCadenceSeconds + 1))

        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(reports.first(where: { $0.signalID == signalID }))
        let associateCount = report.recentOutcomes.filter { outcome in
            switch outcome {
            case .routed(let v), .routedButVerbStubbed(let v): return v == "associate"
            default: return false
            }
        }.count
        #expect(associateCount >= 1,
            "corpus lane must emit at least one AssociateFrame for the near pair")

        // The persisted association endpoints are the canonical Drawers.
        let estate = try await kit.estate(for: handle)
        let associations = try await estate.allAssociations()
        let pairEndpointSets = associations.map {
            Set([$0.sourceDrawerId, $0.targetDrawerId].compactMap { $0 })
        }
        #expect(pairEndpointSets.contains(Set([a.id, b.id])),
            "association must link the two owning drawers; got \(pairEndpointSets)")
    }
}

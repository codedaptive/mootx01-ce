// FingerprintLaneTests.swift
//
// Verifies that the Fingerprint256 ("distillation-features-v1") lane is
// wired into RecallDirector.
//
// Coverage:
//  T1 — Sketch carries fingerprint: compileSketch populates queryFingerprint
//       for queries with named entities; nil for queries with none.
//  T2 — Lane queried and fused at all three sites: corpusOnly, hybrid, and
//       unionBest all return a Lane B hit when distillation entries exist.
//  T3 — Budget sums to weights.vector: combined Hamming + Dense contribution
//       cannot exceed weights.vector (each lane gets 0.5× share).
//  T4 — Contrastive fingerprint rescue: a drawer with a matching structural
//       fingerprint out-ranks a drawer with no fingerprint match when the
//       dense lane is saturated (identical embeddings, no discrimination).
//  T5 — Dark-lane no-penalty: absent Lane B entries produce the same score
//       for a fingerprint query as for a non-entity query (no penalty for
//       the fingerprint being dark).
//
// Design note: Lane B entries are written via vectorStore.addVector with
// modelID "distillation-features-v1" (the lane key used by DistillationCycle
// and RecallDirector). The probe is computed by
// DistillationPipeline.queryFingerprint + defaultExtractor (capitalization
// heuristic: non-first-word capitalized words are named entities).

import Testing
import Foundation
import EngramLib
import LocusKit
import CorpusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateML
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Fingerprint Lane B")
struct FingerprintLaneTests {

    // MARK: - Constants

    private let t0 = Date(timeIntervalSince1970: 1_750_000_000)
    /// Lane key for structural fingerprint entries in the VectorStore.
    private let laneBModelID = "distillation-features-v1"

    // MARK: - Helpers

    /// Open an estate with a corpus and a standalone VectorStore.
    ///
    /// The corpus uses the provided `provider` for the dense float lane.
    /// Pass `ConstantFloatProvider(value: 0.5)` for a saturated dense lane
    /// (zero discrimination); the default `HashFloatProvider` varies by content.
    ///
    /// - Parameters:
    ///   - ownerSuffix:  Unique suffix for the owner identifier (test isolation).
    ///   - provider:     Embedding provider used for the dense float lane.
    ///                   Defaults to `HashFloatProvider`, which produces
    ///                   content-dependent deterministic 384-d vectors.
    func openEstate(
        ownerSuffix: String,
        provider: any EmbeddingProvider & Sendable = HashFloatProvider(modelID: "test-miniLM-v1")
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "fp-lane-tests-\(ownerSuffix)")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)

        try await kit.registerCorpus(try await attachedCorpus(kit, handle, models: [.lsa(provider: provider)]), for: handle)

        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        await kit.registerVectorStore(vectorStore, for: handle)

        return (kit, handle)
    }

    /// Capture a drawer, index it in the corpus, and store a Lane A RI-binary
    /// vector. Returns the drawer id.
    func captureAndIngest(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        content: String,
        suffix: String = "default"
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "fp-lane-tests",
            latticeAnchor: .udc("000"),
            addedBy: "fp-lane-tests-\(suffix)",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: t0)
        let corpus = try #require(await kit.corpusKits[handle])
        try await corpus.indexContent(id: drawer.id, now: t0)
        // Store Lane A (RI binary) vector by embedding through the corpus.
        let vectorStore = try #require(await kit.vectorStores[handle])
        let engram = try await corpus.embed(content)
        let modelID = await corpus.modelID
        try await vectorStore.addVector(
            itemID: drawer.id, engram: engram,
            modelID: modelID, modelVersion: "1.0", filedAt: t0)
        return drawer.id
    }

    /// Write a Lane B fingerprint for `drawerID` into the estate's VectorStore.
    ///
    /// The fingerprint is computed from `content` via
    /// `DistillationPipeline.featureHash` applied to each feature extracted by
    /// `defaultExtractor`. Mirrors the write path in DistillationCycle.
    func writeLaneBFingerprint(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        drawerID: String,
        content: String
    ) async throws {
        // Build the fingerprint the same way DistillationCycle would.
        let fingerprint = DistillationPipeline.queryFingerprint(
            query: content,
            extractFeatures: DistillationPipeline.defaultExtractor)
        // Zero fingerprint means no structural features — DistillationCycle skips
        // the write in this case (§7.5). Mirror that skip here so tests that
        // expect Lane B to be dark are not accidentally primed with a zero probe.
        guard fingerprint != .zero else { return }
        let vectorStore = try #require(await kit.vectorStores[handle])
        try await vectorStore.addVector(
            itemID: drawerID, engram: fingerprint,
            modelID: laneBModelID, modelVersion: "1", filedAt: t0)
    }

    /// Build a unionBest recall request with matrixAware scoring.
    func fingerprintUnionBestRequest(queryText: String) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, limit: 20),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 20,
            fallback: .allowDegraded,
            queryText: queryText,
            origin: .external
        )
    }
}

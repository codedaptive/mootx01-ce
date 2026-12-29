// RecallDirectorDiscriminativeScoringTests.swift
// RecallDirectorDiscriminativeScoringTests: M3 discriminative scoring mode.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - RecallDirectorDiscriminativeScoringTests (M3)

/// Covers the `discriminative` scoring mode added in M3.
///
/// Tests:
///  29. GLKRecallScoring.allCases.count == 4 (pinned count with discriminative)
///  30. discriminative succeeds and returns hits on a locus-only estate
///  31. discriminative scores ≤ rrf scores when the dense lane is saturated
///  32. rrf scores are byte-identical to discriminative when no dense lane is present
@Suite("RecallDirector M3 discriminative scoring mode", .serialized, .scratchDirectory)
struct RecallDirectorDiscriminativeScoringTests {

    // MARK: - 29. Case count pin

    /// CaseIterable must cover exactly four cases after M3. This is a compile-time
    /// structural pin: if any future commit drops or renames a case the test fails.
    @Test("GLKRecallScoring.allCases.count == 4 after discriminative added")
    func glkRecallScoringHasFourCases() {
        #expect(GLKRecallScoring.allCases.count == 4,
                "Expected raw, rrf, matrixAware, discriminative — got \(GLKRecallScoring.allCases.count)")
        let names = Set(GLKRecallScoring.allCases.map { $0.rawValue })
        #expect(names.contains("discriminative"), "discriminative case must be present")
    }

    // MARK: - 30. Discriminative succeeds on a locus-only estate

    /// `.discriminative` on a `unionBest` recall must not throw and must return
    /// hits when a drawer exists. No corpus registered — discrimination factor is
    /// 1.0 (no dense lane = no spreads to average), so scores equal buffer.final.
    @Test("discriminative scoring on unionBest locus-only estate succeeds")
    func discriminativeScoringSucceedsAndReturnsHits() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-disc-basic-\(UUID())")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let frame = CaptureFrame(content: "discriminative basic test content",
                                 channel: .typed, room: "disc-test",
                                 latticeAnchor: .udc("000"),
                                 addedBy: "disc-test", embeddingModelID: "test-v1")
        _ = try await kit.capture(handle, frame, now: directorCaptureNow)

        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed],
                               hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .discriminative,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty,
                ".discriminative scoring on unionBest must return hits when a drawer exists")
        try await kit.close(handle)
    }

    // MARK: - 31. Discriminative differs from rrf on saturated dense lane

    /// When every seeded item has identical content (deterministic embedding →
    /// identical vectors → cosine spread ≈ 0), `denseDiscriminationFactor` ≈ 0
    /// and `.discriminative` scores are ≈ 0 × buffer.final ≈ 0, while `.rrf`
    /// scores equal buffer.final > 0.  At least one discriminative score must
    /// be strictly less than the corresponding rrf score.
    ///
    /// Uses `EmbeddingModel.deterministic` (the FNV-1a + FloatSimHash model)
    /// so embeddings are consistent across runs without a model dependency.
    @Test("discriminative scores < rrf scores when dense lane is saturated")
    func discriminativeScoringDiffersFromRrfOnSaturatedDenseLane() async throws {
        // Set up an estate with corpus and vector so the dense lane is live.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-disc-saturated-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Build an attached corpus + vector store (same pattern as DenseSignalTests).
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        let vsStorage = InMemoryStorage(configuration:
            EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)

        // File five items with IDENTICAL content so their embeddings are
        // identical and cosine similarities collapse to a single value
        // (maxSim == minSim → spread = 0 → denseDiscriminationFactor = 0).
        let identicalContent = "saturated dense test content identical"
        for i in 0..<5 {
            let captureFrame = CaptureFrame(
                content: identicalContent, channel: .typed,
                room: "disc-saturated", latticeAnchor: .udc("000"),
                addedBy: "disc-test", embeddingModelID: modelID)
            let drawer = try await kit.capture(handle, captureFrame, now: now.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: now)
            let engram = try await corpus.embed(identicalContent)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram,
                modelID: modelID, modelVersion: "1.0", filedAt: now)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)

        let baseFrame = RecallFrame(filterChain: [.unconfirmed],
                                    hydrationLevel: .structured,
                                    ordering: .byEventTimeDesc)

        // Run .rrf (baseline: uses buffer.final, unmodified by discrimination factor).
        let rrfRequest = GLKRecallRequest(
            frame: baseFrame, mode: .unionBest, scoring: .rrf,
            limit: 10, fallback: .failClosed, queryText: identicalContent,
            origin: .internal)
        let rrfResult = try await kit.recall(handle, rrfRequest, now: directorCaptureNow.addingTimeInterval(3_600))

        // Run .discriminative on the same estate.
        let discRequest = GLKRecallRequest(
            frame: baseFrame, mode: .unionBest, scoring: .discriminative,
            limit: 10, fallback: .failClosed, queryText: identicalContent,
            origin: .internal)
        let discResult = try await kit.recall(handle, discRequest, now: directorCaptureNow.addingTimeInterval(3_600))

        #expect(!rrfResult.hits.isEmpty, "rrf must return hits")
        #expect(!discResult.hits.isEmpty, "discriminative must return hits")
        #expect(rrfResult.hits.count == discResult.hits.count,
                "hit count must be the same (only ranking differs)")

        // Build score maps by id for comparison. Explicit [RowID: Float] annotation
        // is required — Swift 6's strict concurrency mode cannot infer Key/Value when
        // the closure body accesses a protocol-typed property chain.
        let rrfScoreByID: [RowID: Float] = Dictionary(uniqueKeysWithValues:
            rrfResult.hits.map { ($0.id, $0.score.final) })
        let discScoreByID: [RowID: Float] = Dictionary(uniqueKeysWithValues:
            discResult.hits.map { ($0.id, $0.score.final) })

        // Every discriminative score must be ≤ the corresponding rrf score.
        var foundStrictlyLess = false
        for (id, rrfScore) in rrfScoreByID {
            if let discScore = discScoreByID[id] {
                #expect(discScore <= rrfScore + 1e-6,
                        "discriminative score must be ≤ rrf score for id \(id): disc=\(discScore) rrf=\(rrfScore)")
                if discScore < rrfScore - 1e-6 {
                    foundStrictlyLess = true
                }
            }
        }
        // On a saturated dense lane (identical content), at least one score must be strictly less.
        #expect(foundStrictlyLess,
                "at least one discriminative score must be strictly < rrf on a saturated dense lane")

        try await kit.close(handle)
    }

    // MARK: - 32. rrf unchanged when no dense lane

    /// Without a corpus registered, `denseDiscriminationFactor` stays 1.0
    /// (no discrimination spreads to average). In that case `.discriminative`
    /// computes `1.0 × buffer.final == buffer.final`, which equals `.rrf`.
    /// This pins that the `.rrf` code path is byte-identical post-M3.
    @Test("rrf and discriminative are equal when no dense lane (factor=1.0)")
    func rrfScoringUnchangedByDiscriminativeModeAddition() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-rrf-unchanged-\(UUID())")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Two drawers, no corpus registered — locus-only lane.
        for (i, content) in ["rrf-parity-alpha content", "rrf-parity-beta content"].enumerated() {
            let f = CaptureFrame(content: content, channel: .typed,
                                 room: "rrf-parity", latticeAnchor: .udc("000"),
                                 addedBy: "rrf-parity", embeddingModelID: "test-v1")
            _ = try await kit.capture(handle, f, now: directorCaptureNow.addingTimeInterval(TimeInterval(i)))
        }

        let baseFrame = RecallFrame(filterChain: [.unconfirmed],
                                    hydrationLevel: .structured,
                                    ordering: .byEventTimeDesc)

        let rrfResult = try await kit.recall(handle, GLKRecallRequest(
            frame: baseFrame, mode: .unionBest, scoring: .rrf,
            limit: 10, fallback: .failClosed, origin: .internal), now: directorCaptureNow.addingTimeInterval(3_600))
        let discResult = try await kit.recall(handle, GLKRecallRequest(
            frame: baseFrame, mode: .unionBest, scoring: .discriminative,
            limit: 10, fallback: .failClosed, origin: .internal), now: directorCaptureNow.addingTimeInterval(3_600))

        #expect(!rrfResult.hits.isEmpty, "rrf must return hits")
        #expect(rrfResult.hits.count == discResult.hits.count,
                "hit count must match")

        // Scores must be equal (factor 1.0 → discriminative == rrf).
        for (rrfHit, discHit) in zip(rrfResult.hits, discResult.hits) {
            #expect(rrfHit.id == discHit.id,
                    "hit order must match: rrf=\(rrfHit.id) disc=\(discHit.id)")
            #expect(abs(rrfHit.score.final - discHit.score.final) < 1e-6,
                    "rrf and discriminative scores must be equal when no dense lane: rrf=\(rrfHit.score.final) disc=\(discHit.score.final)")
        }
        try await kit.close(handle)
    }
}

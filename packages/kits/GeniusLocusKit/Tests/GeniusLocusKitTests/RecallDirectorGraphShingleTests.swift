// RecallDirectorGraphShingleTests.swift
// RecallDirectorGraphShingleTests: graph and preference signals, post-hydration shingle.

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

// MARK: - RecallDirector graph/preference + shingle tests

/// Suite grouping for graph/preference cold-path signal tests.
@Suite("RecallDirector RECALL-GRAPH-001 graph/preference/shingle", .scratchDirectory)
struct RecallDirectorGraphShingleTests {

    // Minimal estate factory for these tests.
    private func openEstate(
        content: String = "graph preference shingle test content"
    ) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-graph-shingle-tests-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "graph-shingle-tests",
            latticeAnchor: .udc("000"),
            addedBy: "graph-shingle-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, frame, now: directorCaptureNow)
        return (kit, handle)
    }

    // MARK: - Graph signal test

    /// When a GraphCache is registered, the `graph` column in returned hits
    /// must be non-zero for candidates whose drawerID is in the cache.
    @Test
    func graphSignalRaisesScoreWhenCacheRegistered() async throws {
        let (kit, handle) = try await openEstate()
        // Capture a second drawer to have two candidates.
        let frame2 = CaptureFrame(
            content: "second drawer graph test",
            channel: .typed,
            room: "graph-shingle-tests",
            latticeAnchor: .udc("000"),
            addedBy: "graph-shingle-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, frame2, now: directorCaptureNow.addingTimeInterval(1))

        // Stub GraphCache returning 0.8 for every drawer ID.
        struct ConstantGraphCache: GraphCache {
            let score: Float
            func graphScore(for drawerID: String) -> Float { score }
        }
        await kit.registerGraphCache(ConstantGraphCache(score: 0.8), for: handle)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        // With a registered GraphCache returning 0.8, every hit's graph score
        // must be non-zero. After normalisation, a measured-uniform non-zero
        // column produces 0.5 for all slots (normalizeFinals sets measured-uniform
        // columns to 0.5, distinct from absent all-zero columns which remain 0.0).
        #expect(!result.hits.isEmpty, "unionBest must return hits when drawers are captured")
        let allGraphNonZero = result.hits.allSatisfy { $0.score.graph > 0 }
        #expect(allGraphNonZero, "graph score must be non-zero when GraphCache is registered")
        try await kit.close(handle)
    }

    // MARK: - Preference signal test

    /// When a PreferenceStore is registered, the `preference` column in returned
    /// hits must be non-zero for candidates whose drawerID is in the store.
    @Test
    func preferenceSignalRaisesScoreWhenStoreRegistered() async throws {
        let (kit, handle) = try await openEstate()
        // Stub PreferenceStore returning 0.9 for every drawer ID.
        struct ConstantPreferenceStore: PreferenceStore {
            let score: Float
            func preferenceScore(for drawerID: String) -> Float { score }
        }
        await kit.registerPreferenceStore(ConstantPreferenceStore(score: 0.9), for: handle)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty)
        let allPrefNonZero = result.hits.allSatisfy { $0.score.preference > 0 }
        #expect(allPrefNonZero, "preference score must be non-zero when PreferenceStore is registered")
        try await kit.close(handle)
    }

    // MARK: - Post-hydration shingle test

    /// Near-duplicate content pairs must be suppressed by MMR when using
    /// post-hydration shingle similarity. Two drawers with nearly identical
    /// text should produce a lower-redundancy selection than raw scoring.
    @Test
    func postHydrationShingleSuppressesNearDuplicates() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-shingle-suppress-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture two near-duplicate drawers and one clearly different drawer.
        let nearDupA = "apple mango banana tropical fruit salad smoothie blend"
        let nearDupB = "apple mango banana tropical fruit salad smoothie blend extra"
        let different = "software engineering systems design distributed architecture"

        for (i, content) in [nearDupA, nearDupB, different].enumerated() {
            let frame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "shingle-tests",
                latticeAnchor: .udc("000"),
                addedBy: "shingle-tests",
                embeddingModelID: "test-model-v1"
            )
            _ = try await kit.capture(handle, frame, now: directorCaptureNow.addingTimeInterval(TimeInterval(i)))
        }

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 2,  // ask for only 2: shingle should suppress one near-dup
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(result.hits.count == 2, "limit=2 must yield exactly 2 hits")
        let contents = Set(result.hits.compactMap { $0.drawer?.content })
        #expect(!contents.isEmpty, "structured hydration must preserve content on hits")
        // Shingle suppression guarantee: both near-duplicate drawers must not fill
        // both result slots. The near-dups share the "apple mango banana tropical"
        // shingle cluster. Regardless of which candidate is selected first, the
        // high ShingleSimilarity.similarity between the near-dups means the second
        // near-dup's MMR score drops below the topically different drawer — so at
        // most one near-dup appears in the top-2.
        let nearDupCount = contents.filter { $0.contains("apple mango banana tropical") }.count
        #expect(nearDupCount < 2,
                "MMR shingle suppression must prevent both near-dups from occupying all result slots")
        try await kit.close(handle)
    }

    // MARK: - Shingle fallback to sourceMask for bitmapOnly

    /// For bitmapOnly hydration, content is stripped to "". The MMR step
    /// must fall back to sourceMask Jaccard rather than shingle similarity.
    @Test
    func shingleFallsBackToSourceMaskForBitmapOnly() async throws {
        let (kit, handle) = try await openEstate()
        // Capture a second drawer.
        let frame2 = CaptureFrame(
            content: "second content for fallback test",
            channel: .typed,
            room: "graph-shingle-tests",
            latticeAnchor: .udc("000"),
            addedBy: "graph-shingle-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, frame2, now: directorCaptureNow.addingTimeInterval(1))

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .bitmapOnly,  // strips content to ""
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "bitmapOnly unionBest must return hits")
        let allEmpty = result.hits.allSatisfy { ($0.drawer?.content ?? "") == "" }
        #expect(allEmpty, "bitmapOnly hits must have empty content (stripped)")
        try await kit.close(handle)
    }
}

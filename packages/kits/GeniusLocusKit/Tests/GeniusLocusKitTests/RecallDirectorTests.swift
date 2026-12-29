// RecallDirectorTests.swift
//
// Coverage for the Recall Director API.
//
// RecallDirectorTests (tests 1-15, in the RecallDirectorTests+*.swift files):
//   1. GLKRecallMode Codable round-trip across all 5 cases (4 original + nodeTreeNative)
//   2. GLKRecallScoring Codable round-trip across all 4 cases
//   3. Legacy recall shim returns the same result as explicit locusOnly request
//   4. locusOnly lane populates only .locusBitmap in each hit's sources
//   5. corpusOnly throws recallLaneUnavailable when failClosed + no corpus registered
//   6. corpusOnly calls only CorpusKit and vector lanes (no locusBitmap)
//   7. hybrid hits contain both locus and corpus sources on a seeded estate
//   8. frontierK never exceeds 256 in any mode
//   9. vector lane uses top-K bounded results (result count ≤ frontierK)
//  10. corpusOnly degrades to locusOnly when allowDegraded and no corpus registered
//  11. unionBest returns hits spanning multiple lanes on seeded estate
//  12. unionBest penalizes redundant candidates via MMR
//  13. unionBest hydration count is <= request.limit
//  14. RecallCandidateBuffer never grows beyond capacity after init
//  15. RecallUnionProfile.signalAgreement reflects multi-source candidates
//
// RecallDirectorSafetyTests (tombstone + hydration), in RecallDirectorSafetyTests.swift:
//  16. unionBestExcludesTombstonedDrawers — corpusOnly; tombstoned drawer absent from hit.drawer
//  17. bitmapOnlyHydrationStripsContentInDirectorPath — hit.drawer.content == "" for bitmapOnly
//  18. structuredHydrationPreservesContentInDirectorPath — content preserved for structured
//  18b. denseFirstPoolBodyFreeStructuredTopKHydrated — body-free pool load, then late hydration: a .structured
//      unionBest recall returns the same hit ids as the .full recall, with content present on the top-k hits
//
// RecallDirectorGraphShingleTests, in RecallDirectorGraphShingleTests.swift:
//  19. graphSignalRaisesScoreWhenCacheRegistered — graph column non-zero when GraphCache registered
//  20. preferenceSignalRaisesScoreWhenStoreRegistered — preference column non-zero when store registered
//  21. postHydrationShingleSuppressesNearDuplicates — MMR suppresses near-dup content pair via shingle
//  22. shingleFallsBackToSourceMaskForBitmapOnly — bitmapOnly hydration uses sourceMask Jaccard, no crash
//
// RecallDirectorAdaptiveLambdaTests (adaptive lambda + scoring branch), in the
// RecallDirectorAdaptiveLambdaTests+*.swift files:
//  23. lambdaReducedOnHighRedundancyCorpus — diversity weight > 0.1 and derived λ < 0.7 on high-redundancy profile
//  24. lambdaDefaultOnLowRedundancyCorpus — diversity weight at base and derived λ ≈ 0.7 on low-redundancy profile
//  25. rrfScoringSkipsMatrixStep — .rrf recall succeeds; final scores in [0, 1] (lane-rank, no matrix blend)
//  26. matrixAwareScoringAppliesMatrixStep — .matrixAware recall applies matrix tier; temporal scores non-zero
//  27. rebuildTemporalWiresThroughRecallScoring — a MatrixTier built by rebuildTemporal is read by the matrix
//      scoring step: .matrixAware recall gives non-zero temporal scores
//
// RecallDirectorMatrixConformanceTests (A-1 combined-buffer conformance), in
// RecallDirectorMatrixConformanceTests.swift:
//  28. allFiveBufferColumnsNonZeroWhenAllSignalSourcesRegistered — combined proof that fieldFit/coOccurrence/
//      temporal (step 5.6) and graph/preference (step 5.7) buffer columns all carry non-zero evidence when a
//      seeded MatrixTier + ConstantGraphCache + ConstantPreferenceStore are registered on the same estate.
//
// RecallDirectorDiscriminativeScoringTests (M3 discriminative mode), in
// RecallDirectorDiscriminativeScoringTests.swift:
//  29. glkRecallScoringHasFourCases — CaseIterable now covers raw, rrf, matrixAware, discriminative
//  30. discriminativeScoringSucceedsAndReturnsHits — discriminative on unionBest with locus-only lane succeeds
//  31. discriminativeScoringDiffersFromRrfOnSaturatedDenseLane — when identical-content items saturate the
//      dense lane (denseDiscriminationFactor < 1), discriminative scores ≤ rrf scores with at least one strictly <
//  32. rrfScoringUnchangedByDiscriminativeModeAddition — rrf scores on an estate without a dense lane
//      equal discriminative scores (factor=1.0 when no discrimination data available)
//
// RecallDirectorLatticeAnchorTests (GLKRecallResult.queryLatticeAnchor — single-derivation
// doctrine), in RecallDirectorLatticeAnchorTests.swift:
//  33. locusOnly carries nil queryLatticeAnchor (no sketch compiled)
//  34. unionBest (no corpus) carries the pre-computed anchor in queryLatticeAnchor

import Testing
import Foundation

let directorCaptureNow = Date(timeIntervalSince1970: 1_709_618_828)
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Recall Director API and locusOnly lane", .scratchDirectory)
struct RecallDirectorTests {

    // MARK: - Estate factories

    /// Open one estate through `GeniusLocusKit` backed by InMemory storage
    /// and capture one drawer, returning the kit, handle, and drawer.
    func openEstateWithOneDrawer(
        content: String = "recall-director test content"
    ) async throws -> (GeniusLocusKit, EstateHandle, Drawer) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-recall-director-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: directorCaptureNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: directorCaptureNow)
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "recall-director-tests",
            latticeAnchor: .udc("000"),
            addedBy: "recall-director-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: directorCaptureNow)
        return (kit, handle, drawer)
    }

    /// Open one estate, capture a drawer, and register a Corpus + VectorStore so
    /// the corpusOnly and hybrid lanes have data to recall against.
    ///
    /// The corpus is attached to the estate and indexes the drawer under its own id,
    /// so BM25 results join back to the same LocusKit drawer. The VectorStore is
    /// seeded with a vector for `drawerID = drawer.id` using the corpus's provider,
    /// so vector results also join back to the same row. The query text that matches
    /// the seeded content is `"fruit mango recall"`.
    func openEstateWithCorpusAndVector(
        content: String = "apple mango banana fruit recall test content"
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, drawer: Drawer) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-rd2-corpus-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: directorCaptureNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: directorCaptureNow)
        let captureFrame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "rd2-corpus-tests",
            latticeAnchor: .udc("000"),
            addedBy: "rd2-corpus-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, captureFrame, now: directorCaptureNow)

        // Corpus: attached to the estate, the drawer indexed under its own id.
        let corpus = try await attachedCorpus(kit, handle)
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        try await corpus.indexContent(id: drawer.id, now: now)

        // VectorStore: separate InMemory storage, vector keyed by drawer.id directly.
        // This lets the RecallDirector join VectorMatch.itemID → LocusKit Drawer.id
        // without an intermediate chunk-to-source mapping step.
        let vsConfig = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let vsStorage = InMemoryStorage(configuration: vsConfig)
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let engram = try await corpus.embed(content)
        let modelID = await corpus.modelID
        try await vectorStore.addVector(
            itemID: drawer.id,
            engram: engram,
            modelID: modelID,
            modelVersion: "1.0",
            filedAt: now
        )

        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)

        return (kit: kit, handle: handle, drawer: drawer)
    }
}

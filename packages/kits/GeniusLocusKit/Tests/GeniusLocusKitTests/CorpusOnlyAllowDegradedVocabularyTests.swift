// CorpusOnlyAllowDegradedVocabularyTests.swift
// §14 degradation stage vocabulary when corpusOnly with allowDegraded falls back to locusOnly,
// and the lane gating on an estate with a vector store but no corpus: corpusOnly gates on the
// corpus alone, and hybrid runs no vector lane without a corpus (the vector lanes read the
// query sketch, which only a registered corpus compiles).
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.
// Rust twins: the snake_case names of the vector-store-only tests.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import EngramLib
@testable import SynapseKit
@testable import GeniusLocusKit

// MARK: - §14 corpusOnly → locusOnly allowDegraded stage vocabulary

/// Verifies that when `corpusOnly` with `allowDegraded` degrades to `locusOnly`
/// (no corpus registered), the result carries the CORPUS-LEVEL stage vocabulary,
/// not the LOCUS-LEVEL vocabulary the inner recallLocusOnly call would emit.
///
/// `recallCorpusOnly` replaces the "locusOnly.matrixAware" and
/// "locusOnly.discriminative" stages the inner recall records with the
/// corpusOnly names, so the caller never sees the locusOnly names. The caller
/// requested a corpusOnly recall; the correct stages are:
///   "corpusOnly.degraded" — corpus was unavailable, fell back to locusOnly
///   "corpusOnly.matrixAware" — matrixAware requested; the LocusOnly recall's raw order applied
/// The wrong stage "locusOnly.matrixAware" must NOT appear.
///
/// The vector-store-only cases register a `VectorStore` holding one vector per
/// drawer under the capture model id "test-model-v1" and under
/// "distillation-features-v1", and no corpus. With no corpus no vector lane
/// runs, so these vectors are never read: corpusOnly still refuses (failClosed)
/// or degrades (allowDegraded), and hybrid returns the locus lane alone.
/// The no-corpus parity cases (stage remap for discriminative, locusOnly
/// scores and order, hybrid locus weight) are in CorpusOnlyNoCorpusParityTests,
/// which shares `openLocusOnlyEstateForDegradTest`.
@Suite("§14 Degradation — corpusOnly allowDegraded stage vocabulary", .serialized)
struct CorpusOnlyAllowDegradedVocabularyTests {

    /// Open a bare locusOnly estate (no corpus registered). The kit has a Locus
    /// store and three drawers but no CorpusKit — triggering the allowDegraded
    /// path in recallCorpusOnly when the caller requests mode=.corpusOnly.
    /// With `withVectorStore`, a `VectorStore` holding a vector for every drawer
    /// is registered. Returns the drawer ids in capture order (drawer i at
    /// `fixedReferenceTime + i` seconds).
    static func openLocusOnlyEstateForDegradTest(
        ownerSuffix: String,
        withVectorStore: Bool = false
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, drawerIDs: [String]) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "degrad-co-vocab-\(ownerSuffix)")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        // Capture drawers at distinct event times so the locus lane has an order to return.
        var drawerIDs: [String] = []
        for i in 0..<3 {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "vocabulary stage test content \(i)",
                channel: .typed,
                room: "vocab-test",
                latticeAnchor: .udc("000"),
                addedBy: "vocab-test",
                embeddingModelID: "test-model-v1"
            ), now: fixedReferenceTime.addingTimeInterval(TimeInterval(i)))
            drawerIDs.append(drawer.id)
        }
        if withVectorStore {
            let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
            let vectors = VectorStore(storage: vectorStorage)
            // One vector per drawer under the capture model id "test-model-v1"
            // and under "distillation-features-v1". With no corpus no vector
            // lane runs, so these vectors are never read.
            let engram = Engram(blocks: 0xA5A5_5A5A_F0F0_0F0F, 0x0123_4567_89AB_CDEF,
                                0xFEDC_BA98_7654_3210, 0x3C3C_C3C3_9696_6969)
            for id in drawerIDs {
                for modelID in ["test-model-v1", "distillation-features-v1"] {
                    try await vectors.addVector(itemID: id, engram: engram, modelID: modelID,
                                                modelVersion: "1.0.0", filedAt: fixedReferenceTime)
                }
            }
            await kit.registerVectorStore(vectors, for: handle)
        }
        // NO corpus registered → corpusOnly with allowDegraded degrades to locusOnly.
        return (kit: kit, handle: handle, drawerIDs: drawerIDs)
    }

    /// A request over the unconfirmed drawers with query text set.
    private func request(
        mode: GLKRecallMode, fallback: RecallFallbackPolicy
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: mode,
            scoring: .rrf,
            limit: 5,
            fallback: fallback,
            queryText: "stage vocabulary test",
            origin: .internal
        )
    }

    /// corpusOnly + allowDegraded + matrixAware:
    ///   MUST contain "corpusOnly.degraded" and "corpusOnly.matrixAware".
    ///   MUST NOT contain "locusOnly.matrixAware" (the inner lane's label).
    @Test("corpusOnly allowDegraded + matrixAware: corpus-level stage labels, not locus-level")
    func corpusOnlyAllowDegradedMatrixAwareVocabulary() async throws {
        let (kit, handle, _) = try await Self.openLocusOnlyEstateForDegradTest(ownerSuffix: "ma")
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .corpusOnly,
            scoring: .matrixAware,
            limit: 5,
            fallback: .allowDegraded,
            queryText: "stage vocabulary test",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: fixedReferenceTime.addingTimeInterval(2))
        // Corpus lane was unavailable — must record the corpus-level degradation.
        #expect(result.degradedStages.contains("corpusOnly.degraded"),
            "corpusOnly allowDegraded must record 'corpusOnly.degraded'; got \(result.degradedStages)")
        // matrixAware was requested — the fallback stage must name the corpus context.
        #expect(result.degradedStages.contains("corpusOnly.matrixAware"),
            "matrixAware on degraded corpusOnly must record 'corpusOnly.matrixAware'; got \(result.degradedStages)")
        // "locusOnly.matrixAware" must NOT appear — caller issued a corpusOnly request,
        // not a locusOnly request; the inner lane's vocabulary must not leak out.
        #expect(!result.degradedStages.contains("locusOnly.matrixAware"),
            "'locusOnly.matrixAware' must not appear in corpusOnly allowDegraded result; got \(result.degradedStages)")
    }

    /// corpusOnly + allowDegraded + rrf (no matrixAware):
    ///   MUST contain "corpusOnly.degraded".
    ///   MUST NOT contain "locusOnly.matrixAware" or "corpusOnly.matrixAware".
    @Test("corpusOnly allowDegraded + rrf: records corpusOnly.degraded, no matrixAware stage")
    func corpusOnlyAllowDegradedRRFVocabulary() async throws {
        let (kit, handle, _) = try await Self.openLocusOnlyEstateForDegradTest(ownerSuffix: "rrf")
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .corpusOnly,
            scoring: .rrf,
            limit: 5,
            fallback: .allowDegraded,
            queryText: "stage vocabulary test rrf",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: fixedReferenceTime.addingTimeInterval(2))
        #expect(result.degradedStages.contains("corpusOnly.degraded"),
            "corpusOnly allowDegraded must record 'corpusOnly.degraded'; got \(result.degradedStages)")
        #expect(!result.degradedStages.contains("locusOnly.matrixAware"),
            "'locusOnly.matrixAware' must not appear for rrf scoring; got \(result.degradedStages)")
        #expect(!result.degradedStages.contains("corpusOnly.matrixAware"),
            "'corpusOnly.matrixAware' must not appear when scoring is rrf; got \(result.degradedStages)")
    }

    /// corpusOnly + failClosed on a vector-store-only estate: the corpus lane
    /// gates on the corpus alone, so the registered vector store does not open it.
    @Test("corpusOnly failClosed, vector store but no corpus: refuses the corpus lane")
    func corpusOnlyVectorStoreOnlyFailClosedRefusesCorpusLane() async throws {
        let (kit, handle, _) = try await Self.openLocusOnlyEstateForDegradTest(
            ownerSuffix: "vs-fc", withVectorStore: true)
        await #expect(throws: GeniusLocusKitError.recallLaneUnavailable(.corpus)) {
            _ = try await kit.recall(handle, request(mode: .corpusOnly, fallback: .failClosed), now: fixedReferenceTime.addingTimeInterval(2))
        }
    }

    /// corpusOnly + allowDegraded on a vector-store-only estate: degrades to
    /// locusOnly, records "corpusOnly.degraded" first, and returns the drawers,
    /// each at final 1.0 with no vector-lane score.
    @Test("corpusOnly allowDegraded, vector store but no corpus: records corpusOnly.degraded")
    func corpusOnlyVectorStoreOnlyAllowDegradedRecordsDegraded() async throws {
        let (kit, handle, drawerIDs) = try await Self.openLocusOnlyEstateForDegradTest(
            ownerSuffix: "vs-ad", withVectorStore: true)
        let result = try await kit.recall(handle, request(mode: .corpusOnly, fallback: .allowDegraded), now: fixedReferenceTime.addingTimeInterval(2))
        #expect(result.degradedStages.first == "corpusOnly.degraded",
            "first stage must be 'corpusOnly.degraded'; got \(result.degradedStages)")
        #expect(Set(drawerIDs).isSubset(of: Set(result.hits.map(\.id))),
            "every captured drawer must be a hit; got \(result.hits.map(\.id))")
        #expect(result.plan.effectiveMode == .locusOnly)
        for hit in result.hits {
            #expect(hit.score.final == 1.0, "hit \(hit.id) final \(hit.score.final)")
            #expect(hit.score.vector == 0, "hit \(hit.id) carries vector score \(hit.score.vector)")
        }
    }

    /// hybrid + failClosed on a vector-store-only estate: no query sketch is
    /// compiled without a corpus, so neither vector lane runs. The hits are the
    /// same, in the same order, as on an identical estate with no vector store,
    /// and none carries a vector-lane score.
    @Test("hybrid, vector store but no corpus: locus lane only")
    func hybridVectorStoreOnlyReturnsLocusOnly() async throws {
        let withStore = try await Self.openLocusOnlyEstateForDegradTest(ownerSuffix: "vs-hy", withVectorStore: true)
        let bare = try await Self.openLocusOnlyEstateForDegradTest(ownerSuffix: "bare-hy")
        let hybrid = request(mode: .hybrid, fallback: .failClosed)
        let withStoreResult = try await withStore.kit.recall(withStore.handle, hybrid, now: fixedReferenceTime.addingTimeInterval(2))
        let bareResult = try await bare.kit.recall(bare.handle, hybrid, now: fixedReferenceTime.addingTimeInterval(2))
        // Ids differ between estates (capture mints them); compare capture positions.
        let withStoreOrder = withStoreResult.hits.compactMap { withStore.drawerIDs.firstIndex(of: $0.id) }
        let bareOrder = bareResult.hits.compactMap { bare.drawerIDs.firstIndex(of: $0.id) }
        #expect(withStoreOrder.count == 3, "every captured drawer must be a hit; got \(withStoreOrder)")
        #expect(withStoreOrder == bareOrder,
            "vector store must not change the hybrid hits; got \(withStoreOrder) vs \(bareOrder)")
        for hit in withStoreResult.hits {
            #expect(hit.score.vector == 0, "hit \(hit.id) carries vector score \(hit.score.vector)")
            #expect(!hit.sources.contains(.vectorHamming), "hit \(hit.id) sourced from the vector lane")
        }
    }
}

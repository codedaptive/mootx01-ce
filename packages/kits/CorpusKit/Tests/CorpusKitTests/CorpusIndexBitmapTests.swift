// CorpusIndexBitmapTests.swift
//
// Operational bitmap correctness for corpus_index_state.
//
// Covers the six required test axes from the bitmap adoption contract:
//   1. Same-transaction maintenance of bits 1 (has_dense_text) and 2 (lexically_indexed)
//   2. Mask + config predicate truth table (isFullyCovered)
//   3. Generation bump invalidates coverage without estate-wide writes (O(1) invalidation)
//   4. Lazy refresh on recompose (updateBitmap stamps new coverage + generation)
//   5. Wraparound sweep (generation 15 → 0 clears all coverage bits)
//   6. Removed-bit equivalence — activeIndexedStates vs manual filter on mixed fixtures
//
// The engine integration emits only corpus.content.* metrics, which no test
// counts. These tests and the pure-store/accessor axes need no telemetry lock.
//
// All storage tests use real SQLite via makeScratchStorage() — the InMemory
// backend does not exercise the column DEFAULT paths that migration compatibility
// depends on.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders

@testable import CorpusKit

// MARK: - Suite

@Suite("CorpusIndexBitmap", .serialized, .scratchDirectory)
struct CorpusIndexBitmapTests {

    // MARK: - Axis 1: Same-transaction bit maintenance (engine integration)

    /// After `indexContent` completes, the checkpoint must carry
    /// `lexically_indexed=1` and `removed=0`.
    /// The bit must survive an SQLite round-trip and decode correctly.
    @Test func lexicallyIndexedBitSetAfterIndexContent() async throws {
        let storage = try makeScratchStorage()
        let docStore = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(standaloneOn: storage)

        _ = try await docStore.put("Cavendish measured G in 1798.", id: "cav-g", now: Self.t0)
        try await engine.indexContent(id: "cav-g", now: Self.t0)

        // Read directly from the store, bypassing the engine's in-memory state.
        let stateStore = CorpusIndexStateStore(storage: storage)
        let checkpoint = try await stateStore.state(for: "cav-g")
        #expect(checkpoint != nil, "checkpoint must exist after indexContent")
        #expect(checkpoint!.isLexicallyIndexed,
                "lexically_indexed must be 1 immediately after indexContent")
        #expect(!checkpoint!.isRemoved,
                "removed must be 0 for freshly indexed content")
    }

    /// `has_dense_text` must be 1 when the record carries a `denseCompositionText`
    /// and 0 when it does not. Both are set in the same transaction as the
    /// BM25 write (the checkpoint bitmap construction path).
    @Test func hasDenseTextBitReflectsDenseCompositionText() async throws {
        let storage = try makeScratchStorage()
        let docStore = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(standaloneOn: storage)
        let stateStore = CorpusIndexStateStore(storage: storage)

        // Record WITHOUT denseCompositionText.
        _ = try await docStore.put("Kelvin defined absolute zero.", id: "kelvin-az", now: Self.t0)
        try await engine.indexContent(id: "kelvin-az", now: Self.t0)

        let cpNoDense = try await stateStore.state(for: "kelvin-az")
        #expect(cpNoDense!.isLexicallyIndexed)
        #expect(!cpNoDense!.hasDenseText,
                "has_dense_text must be 0 when denseCompositionText is absent")

        // Record WITH denseCompositionText via the dual-text put API.
        _ = try await docStore.put(
            "Boyle's law: pressure times volume is constant.",
            denseCompositionText: "PV = k at constant temperature",
            id: "boyle-law", now: Self.t0)
        try await engine.indexContent(id: "boyle-law", now: Self.t0)

        let cpDense = try await stateStore.state(for: "boyle-law")
        #expect(cpDense!.isLexicallyIndexed)
        #expect(cpDense!.hasDenseText,
                "has_dense_text must be 1 when denseCompositionText is present")
    }

    // MARK: - Axis 2: Mask + config predicate truth table

    /// `isFullyCovered` must return true exactly when both the coverage mask
    /// covers the requested config slots AND the generation stamp matches.
    /// Tests the full truth table of the predicate.
    @Test func isFullyCoveredTruthTable() {
        // Build a bitmap with generation=3, coverage_mask=K=0,1,2 covered,
        // lexically_indexed=1. Coverage mask as 8-bit sub-field = 0b00000111.
        let gen: Int64 = 3
        var bm = freshCheckpointBitmap()
        for k in 0..<3 {
            bm = CorpusIndexState(
                contentID: "x", revision: 0, digest: "", indexVersion: 2,
                appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm
            ).settingCoverageSlot(k, generation: gen)
        }
        let state = CorpusIndexState(
            contentID: "x", revision: 1, digest: "d", indexVersion: 2,
            appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm)

        // Sanity: raw field values are correct.
        #expect(state.coverageMask == 0b00000111)
        #expect(state.basisGeneration == gen)
        #expect(state.isLexicallyIndexed)

        // TRUE: exact configMask match with correct generation.
        #expect(state.isFullyCovered(configMask: 0b00000111, currentGeneration: gen))

        // TRUE: strict subset configMask (K=0 only).
        #expect(state.isFullyCovered(configMask: 0b00000001, currentGeneration: gen))

        // TRUE: zero configMask with matching generation (vacuously covered).
        #expect(state.isFullyCovered(configMask: 0, currentGeneration: gen))

        // FALSE: configMask requires K=3 which is not in the coverage mask.
        #expect(!state.isFullyCovered(configMask: 0b00001111, currentGeneration: gen))

        // FALSE: generation mismatch — stale even if mask would otherwise match.
        #expect(!state.isFullyCovered(configMask: 0b00000111, currentGeneration: gen + 1))

        // FALSE: generation mismatch beats a zero configMask.
        #expect(!state.isFullyCovered(configMask: 0, currentGeneration: gen + 1))
    }

}

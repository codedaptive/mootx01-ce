// CorpusIndexBitmapTests: coverage tests. The suite and its traits are declared in CorpusIndexBitmapTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit

extension CorpusIndexBitmapTests {
    // MARK: - Axis 3: Generation bump invalidates without estate-wide writes
    /// After `incrementBasisGeneration`, existing rows retain their original
    /// bitmap (no writes issued to `corpus_index_state` rows). Their coverage
    /// is invalidated purely because the in-memory generation counter advanced.
    @Test func generationBumpInvalidatesCoverageWithoutRowWrites() async throws {
        let (store, _) = try await Self.makeStateStore()

        // Insert a row covered at generation 0 (K=5, corpus-deterministic).
        var bm = freshCheckpointBitmap()
        bm = CorpusIndexState(
            contentID: "row-det", revision: 0, digest: "", indexVersion: 2,
            appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm
        ).settingCoverageSlot(5, generation: 0)
        try await Self.insertActiveState(store: store, contentID: "row-det", bitmap: bm)

        // Covered under generation 0.
        let before = try await store.state(for: "row-det")!
        #expect(before.isFullyCovered(configMask: 0b100000, currentGeneration: 0),
                "must be covered before generation bump")

        // Bump the global generation.
        let gen1 = try await store.incrementBasisGeneration()
        #expect(gen1 == 1)

        // Row bitmap must be UNCHANGED — the O(1) invalidation design tenet.
        let after = try await store.state(for: "row-det")!
        #expect(after.operationalBitmap == before.operationalBitmap,
                "operational_bitmap must not change on generation bump — O(1) invalidation")

        // But coverage reads as stale because the generation stamp no longer matches.
        #expect(!after.isFullyCovered(configMask: 0b100000, currentGeneration: gen1),
                "stale generation stamp must report uncovered under the new generation")
    }

    // MARK: - Axis 4: Lazy refresh on recompose
    /// The backfill path calls `updateBitmap` to stamp new coverage and the
    /// new generation. After the refresh, `isFullyCovered` returns true under
    /// the new generation; other checkpoint fields (revision, digest) are
    /// unchanged.
    @Test func lazyRefreshOnRecomposeStampsNewGeneration() async throws {
        let (store, _) = try await Self.makeStateStore()

        // Insert a row at generation 0, K=2 (corpus-lsa-v1) covered.
        var bm = freshCheckpointBitmap()
        bm = CorpusIndexState(
            contentID: "lsa-row", revision: 7, digest: "dig7", indexVersion: 2,
            appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm
        ).settingCoverageSlot(2, generation: 0)
        try await store.advance(CorpusIndexState(
            contentID: "lsa-row", revision: 7, digest: "dig7",
            indexVersion: 2, appliedCursor: nil, updatedAt: Self.t0,
            operationalBitmap: bm))

        // Bump global generation to 1.
        let gen1 = try await store.incrementBasisGeneration()
        #expect(gen1 == 1)
        let stale = try await store.state(for: "lsa-row")!
        #expect(!stale.isFullyCovered(configMask: 0b00100, currentGeneration: gen1),
                "must be stale after generation bump")

        // Simulate the backfill path: read current state, stamp new slot + generation.
        let refreshed = stale.settingCoverageSlot(2, generation: gen1)
        try await store.updateBitmap(contentID: "lsa-row", bitmap: refreshed)

        // After the lazy refresh, revision and digest are unchanged.
        let after = try await store.state(for: "lsa-row")!
        #expect(after.revision == 7, "revision must be preserved by updateBitmap")
        #expect(after.digest == "dig7", "digest must be preserved by updateBitmap")

        // Coverage is valid under gen 1.
        #expect(after.isFullyCovered(configMask: 0b00100, currentGeneration: gen1),
                "lazy-refreshed row must report covered under the new generation")

        // Still stale under generation 0.
        #expect(!after.isFullyCovered(configMask: 0b00100, currentGeneration: 0),
                "row must report stale under the OLD generation after a gen-1 refresh")
    }

    // MARK: - Axis 5: Wraparound sweep
    /// When the generation counter wraps from 15 to 0, `resetGenerationSweep`
    /// clears all coverage bits and generation stamps from every content row.
    /// After the sweep every row reads as uncovered; `lexically_indexed` is
    /// preserved (the sweep targets only bits 4–15).
    @Test func wraparoundSweepClearsAllCoverageBits() async throws {
        let (store, _) = try await Self.makeStateStore()

        // row-a: K=0 covered at gen=0.
        var bmA = freshCheckpointBitmap()
        bmA = CorpusIndexState(contentID: "row-a", revision: 0, digest: "", indexVersion: 2,
                               appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bmA)
            .settingCoverageSlot(0, generation: 0)
        try await Self.insertActiveState(store: store, contentID: "row-a", bitmap: bmA)

        // row-b: K=2 + K=5 covered at gen=0.
        var bmB = freshCheckpointBitmap()
        bmB = CorpusIndexState(contentID: "row-b", revision: 0, digest: "", indexVersion: 2,
                               appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bmB)
            .settingCoverageSlot(2, generation: 0)
        bmB = CorpusIndexState(contentID: "row-b", revision: 0, digest: "", indexVersion: 2,
                               appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bmB)
            .settingCoverageSlot(5, generation: 0)
        try await Self.insertActiveState(store: store, contentID: "row-b", bitmap: bmB)

        // row-c: lexically_indexed=1, no coverage.
        try await Self.insertActiveState(
            store: store, contentID: "row-c", bitmap: freshCheckpointBitmap())

        // Pump the generation counter to 15.
        var gen: Int64 = 0
        for _ in 0..<15 { gen = try await store.incrementBasisGeneration() }
        #expect(gen == 15, "must reach 15 before wraparound")

        // Wrap to 0.
        let afterWrap = try await store.incrementBasisGeneration()
        #expect(afterWrap == 0, "generation must wrap to 0 after 15")

        // Execute the sweep.
        try await store.resetGenerationSweep()

        // Global counter is 0.
        #expect(try await store.basisGeneration() == 0,
                "global generation must be 0 after sweep")

        // All content rows: coverage_mask=0, basisGeneration=0,
        // lexically_indexed preserved, not covered under any config.
        for id in ["row-a", "row-b", "row-c"] {
            let s = try await store.state(for: id)!
            #expect(s.coverageMask == 0,
                    "coverage_mask must be 0 after sweep for \(id)")
            #expect(s.basisGeneration == 0,
                    "generation stamp must be 0 after sweep for \(id)")
            #expect(s.isLexicallyIndexed,
                    "lexically_indexed must survive the sweep for \(id)")
            #expect(!s.isFullyCovered(configMask: 0b111111, currentGeneration: 0),
                    "all rows must be uncovered immediately after sweep for \(id)")
        }
    }
}

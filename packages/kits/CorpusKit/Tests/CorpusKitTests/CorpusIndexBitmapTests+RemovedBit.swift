// CorpusIndexBitmapTests: removed bit tests. The suite and its traits are declared in CorpusIndexBitmapTests.swift.
// Past 150 lines: the index bitmap's removed bit and basis-generation counter, from the mixed-fixture equivalence through the store to the accessor math; three tests of one bitmap field set.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit

extension CorpusIndexBitmapTests {
    // MARK: - Axis 6: Removed-bit equivalence on mixed fixtures
    /// `activeIndexedStates()` must return exactly the rows where
    /// `isLexicallyIndexed == true && isRemoved == false`, and must agree
    /// with a manual filter of `allStates()` on a fixture containing active,
    /// removed, feed-cursor, and never-indexed rows.
    @Test func removedBitEquivalenceOnMixedFixture() async throws {
        let (store, _) = try await Self.makeStateStore()

        // active1: lexically_indexed=1, removed=0 — MUST appear.
        try await Self.insertActiveState(
            store: store, contentID: "active1", bitmap: freshCheckpointBitmap())

        // active2: lexically_indexed=1, removed=0, plus K=1 coverage — MUST appear.
        var bmActive2 = freshCheckpointBitmap()
        bmActive2 = CorpusIndexState(contentID: "active2", revision: 0, digest: "", indexVersion: 2,
                                     appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bmActive2)
            .settingCoverageSlot(1, generation: 0)
        try await Self.insertActiveState(store: store, contentID: "active2", bitmap: bmActive2)

        // removed1: first insert as active, then soft-remove — must NOT appear.
        try await Self.insertActiveState(
            store: store, contentID: "removed1", bitmap: freshCheckpointBitmap())
        try await store.softRemove(contentID: "removed1", now: Self.t1)

        // feed-cursor sentinel: operational_bitmap=0 (no lifecycle bits) — must NOT appear.
        try await store.advance(CorpusIndexState(
            contentID: "\u{1F}feed",
            revision: 0, digest: "", indexVersion: 2,
            appliedCursor: "cursor-42", updatedAt: Self.t0,
            operationalBitmap: 0))   // feedCursorBitmap = 0

        // never-indexed: operational_bitmap=0, never went through the engine — must NOT appear.
        try await store.advance(CorpusIndexState(
            contentID: "no-index",
            revision: 0, digest: "", indexVersion: 2,
            appliedCursor: nil, updatedAt: Self.t0,
            operationalBitmap: 0))

        // activeIndexedStates must return exactly {active1, active2}.
        let active = try await store.activeIndexedStates()
        let activeIDs = Set(active.map(\.contentID))
        #expect(activeIDs == ["active1", "active2"],
                "activeIndexedStates must return only non-removed lexically-indexed rows")

        // Manual filter of allStates must agree.
        let all = try await store.allStates()
        let manualIDs = Set(
            all.filter { $0.isLexicallyIndexed && !$0.isRemoved }.map(\.contentID))
        #expect(activeIDs == manualIDs,
                "activeIndexedStates must agree with manual isLexicallyIndexed && !isRemoved filter")

        // Verify the removed row has the correct tombstone state.
        let removedState = try await store.state(for: "removed1")
        #expect(removedState != nil, "soft-removed row must be retained as a tombstone")
        #expect(removedState!.isRemoved, "removed flag must be 1")
        #expect(!removedState!.isLexicallyIndexed, "lexically_indexed must be 0")
        #expect(removedState!.revision == 0, "revision must be reset to 0")
        #expect(removedState!.digest == "", "digest must be reset to empty")

        // Verify the feed-cursor sentinel carries a zero bitmap.
        let feedState = try await store.state(for: "\u{1F}feed")
        #expect(feedState?.operationalBitmap == 0,
                "feed-cursor sentinel must carry operational_bitmap=0")
        #expect(feedState?.isLexicallyIndexed == false,
                "feed-cursor sentinel must not appear lexically indexed")
    }

    // MARK: - Store: basis-generation counter semantics
    /// `basisGeneration()` returns 0 before any retrain (no singleton row),
    /// increments monotonically, and wraps at 16.
    @Test func basisGenerationCounterWrapsAt16() async throws {
        let (store, _) = try await Self.makeStateStore()

        // No singleton row: returns 0.
        #expect(try await store.basisGeneration() == 0)

        // Increment 1 → 1.
        let g1 = try await store.incrementBasisGeneration()
        #expect(g1 == 1)
        #expect(try await store.basisGeneration() == 1, "basisGeneration must persist")

        // Pump to 14.
        for _ in 2...14 { _ = try await store.incrementBasisGeneration() }
        #expect(try await store.basisGeneration() == 14)

        // 14 → 15.
        let g15 = try await store.incrementBasisGeneration()
        #expect(g15 == 15)

        // 15 → 0 (modulo 16 wraparound).
        let g0 = try await store.incrementBasisGeneration()
        #expect(g0 == 0, "generation must wrap to 0 from 15")
        #expect(try await store.basisGeneration() == 0)

        // Continue from 0.
        let g1again = try await store.incrementBasisGeneration()
        #expect(g1again == 1)
    }

    // MARK: - Accessor unit tests (no storage)
    /// Verifies the mask/shift arithmetic in `settingCoverageSlot`,
    /// `clearingCoverageAndGeneration`, and the bit-field accessors is
    /// correct in pure Swift without any persistence layer.
    @Test func bitmapFieldAccessorMathIsCorrect() {
        let gen: Int64 = 7
        // Build a bitmap: lexically_indexed=1, K=1+2+4 covered, generation=7.
        var bm = freshCheckpointBitmap()
        for k in [1, 2, 4] {
            bm = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                  appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm)
                .settingCoverageSlot(k, generation: gen)
        }
        let state = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                     appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: bm)

        // coverage_mask: K=1,2,4 → bits 5,6,8 → 8-bit sub-field = 0b00010110 = 0x16
        #expect(state.coverageMask == 0b00010110)
        #expect(state.basisGeneration == gen)
        #expect(state.isLexicallyIndexed)
        #expect(!state.isRemoved)
        #expect(!state.hasDenseText)

        // clearingCoverageAndGeneration resets bits 4–15 only;
        // lexically_indexed (bit 2) survives.
        let clearedBm = state.clearingCoverageAndGeneration()
        let cleared = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                       appliedCursor: nil, updatedAt: Self.t0, operationalBitmap: clearedBm)
        #expect(cleared.coverageMask == 0)
        #expect(cleared.basisGeneration == 0)
        #expect(cleared.isLexicallyIndexed, "lexically_indexed survives clearingCoverageAndGeneration")
        #expect(!cleared.isRemoved)

        // softRemovedBitmap: removed=1, lexically_indexed=0, coverage=0.
        let removedState = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                            appliedCursor: nil, updatedAt: Self.t0,
                                            operationalBitmap: softRemovedBitmap())
        #expect(removedState.isRemoved)
        #expect(!removedState.isLexicallyIndexed)
        #expect(removedState.coverageMask == 0)
        #expect(removedState.basisGeneration == 0)

        // Generation wraps correctly in settingCoverageSlot (modulo 16).
        let genOver = Int64(17)   // 17 % 16 = 1
        let wrappedBm = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                         appliedCursor: nil, updatedAt: Self.t0,
                                         operationalBitmap: freshCheckpointBitmap())
            .settingCoverageSlot(0, generation: genOver)
        let wrappedState = CorpusIndexState(contentID: "x", revision: 0, digest: "", indexVersion: 2,
                                            appliedCursor: nil, updatedAt: Self.t0,
                                            operationalBitmap: wrappedBm)
        #expect(wrappedState.basisGeneration == 1,
                "generation must be stored modulo 16 (17 % 16 == 1)")
    }
}

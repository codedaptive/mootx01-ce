// RecallTraceItemTests+MarkRecallTraceUsed.swift: the markRecallTraceUsed tests (§ 3 and § 4) of RecallTraceItemTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension RecallTraceItemTests {

    // MARK: - § 3  markRecallTraceUsed

    @Test("markRecallTraceUsed sets bit 0 and persists")
    func markUsedFlipsBitZero() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let item = RecallTraceItem(
            id: "trace-mark",
            target: "drawer-abc",
            recalledAt: t(1_700_000_000),
            operationalBitmap: 0
        )
        try await store.insertRecallTrace(item)
        #expect(!(try await store.getRecallTrace(id: "trace-mark"))!.used)

        try await store.markRecallTraceUsed(id: "trace-mark", now: t(1_700_001_000))

        let marked = try await store.getRecallTrace(id: "trace-mark")
        let got = try #require(marked)
        #expect(got.used)
        #expect(got.operationalBitmap & RecallTraceItem.flagUsed != 0)
    }

    @Test("markRecallTraceUsed preserves bits other than bit 0")
    func markUsedPreservesOtherBits() async throws {
        let (store, url) = try await TestStorage.makeStore()

        // Bit 2 pre-set; mark used; bit 2 must survive.
        let item = RecallTraceItem(
            id: "trace-bits",
            target: "drawer-abc",
            recalledAt: t(1_700_000_000),
            operationalBitmap: 0b100  // bit 2
        )
        try await store.insertRecallTrace(item)
        try await store.markRecallTraceUsed(id: "trace-bits", now: t(1_700_001_000))

        let got = try #require(try await store.getRecallTrace(id: "trace-bits"))
        #expect(got.used)
        #expect(got.operationalBitmap & 0b100 != 0, "bit 2 must survive markUsed")
    }

    @Test("markRecallTraceUsed is idempotent — second call does not throw")
    func markUsedIsIdempotent() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let item = RecallTraceItem(
            id: "trace-idem",
            target: "drawer-abc",
            recalledAt: t(1_700_000_000)
        )
        try await store.insertRecallTrace(item)
        try await store.markRecallTraceUsed(id: "trace-idem", now: t(1_700_001_000))
        // Second call on already-marked row must not throw.
        try await store.markRecallTraceUsed(id: "trace-idem", now: t(1_700_002_000))

        let got = try #require(try await store.getRecallTrace(id: "trace-idem"))
        #expect(got.used)
    }

    // MARK: - § 4  markRecallTraceUsed — missing id

    @Test("markRecallTraceUsed throws recallTraceItemNotFound for unknown id")
    func markUsedMissingIdThrows() async throws {
        let (store, url) = try await TestStorage.makeStore()

        await #expect(throws: LocusKitError.recallTraceItemNotFound(id: "ghost")) {
            try await store.markRecallTraceUsed(id: "ghost", now: t(1_700_001_000))
        }
    }
}

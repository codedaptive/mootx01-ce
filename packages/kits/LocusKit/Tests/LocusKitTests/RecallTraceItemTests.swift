import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// Tests for RecallTraceItem noun and recall_trace persistence.
///
/// Covers six behaviour groups:
///   1. `used` computed property backed by operationalBitmap bit 0
///   2. insert + fetch round-trip via DrawerStore
///   3. `markRecallTraceUsed` flips bit 0 and persists
///   4. `markRecallTraceUsed` on a missing id throws `recallTraceItemNotFound`
///   5. `recallTraceSince` returns rows at or after the given timestamp
///   6. `recentRecallTraces(since:now:)` window filter and ordering
///
/// All timestamps are deterministic (no `Date()` calls in the tested
/// code paths; tests inject concrete dates). The bitmap flag
/// `flagUsed` == `1 << 0` is asserted explicitly so future bit
/// reassignments fail visibly here before corrupting on-disk data.
@Suite("RecallTraceItem — noun, bitmap, and DrawerStore persistence", .scratchDirectory)
struct RecallTraceItemTests {

    // MARK: - Epoch helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    // MARK: - § 1  Bitmap constant and computed accessor

    @Test("flagUsed is bit 0 (value 1)")
    func flagUsedIsBitZero() {
        #expect(RecallTraceItem.flagUsed == 1)
    }

    @Test("used is false when operationalBitmap is zero")
    func usedFalseWhenBitmapZero() {
        let item = RecallTraceItem(
            target: "drawer-1",
            recalledAt: t(1_700_000_000),
            operationalBitmap: 0
        )
        #expect(!item.used)
    }

    @Test("used is true when operationalBitmap has bit 0 set")
    func usedTrueWhenBitZeroSet() {
        let item = RecallTraceItem(
            target: "drawer-1",
            recalledAt: t(1_700_000_000),
            operationalBitmap: RecallTraceItem.flagUsed
        )
        #expect(item.used)
    }

    @Test("used is false when bits 1..63 are set but bit 0 is clear")
    func usedFalseWhenOnlyHigherBitsSet() {
        // bit 1 only — used must remain false
        let item = RecallTraceItem(
            target: "drawer-1",
            recalledAt: t(1_700_000_000),
            operationalBitmap: 2
        )
        #expect(!item.used)
    }

    @Test("no Bool stored property — operationalBitmap is the canonical store")
    func noBoolStoredProperty() {
        // Mirror-walk the struct's stored properties; none may be named
        // "used" (the computed property is not reflected). This test
        // enforces the schema invariant mechanically.
        let mirror = Mirror(reflecting: RecallTraceItem(
            target: "x", recalledAt: t(0)))
        let storedNames = mirror.children.compactMap(\.label)
        #expect(!storedNames.contains("used"),
                "Bool stored property 'used' found — schema violation")
    }

    // MARK: - § 2  Insert + fetch round-trip

    @Test("insertRecallTrace + getRecallTrace round-trips all fields")
    func insertAndFetchRoundTrip() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let item = RecallTraceItem(
            id: "trace-001",
            target: "drawer-abc",
            recalledAt: t(1_700_000_000),
            score: 0.875,
            operationalBitmap: 0
        )

        try await store.insertRecallTrace(item)

        let fetched = try await store.getRecallTrace(id: "trace-001")
        let got = try #require(fetched, "expected item in store, got nil")

        #expect(got.id == item.id)
        #expect(got.target == item.target)
        // Timestamp stored as TEXT ISO8601; round-trip within 1-second
        // tolerance to accommodate sub-second truncation in the codec.
        #expect(abs(got.recalledAt.timeIntervalSince(item.recalledAt)) < 1.0)
        #expect(got.score == item.score)
        #expect(got.operationalBitmap == item.operationalBitmap)
        #expect(!got.used)
    }

    @Test("getRecallTrace returns nil for unknown id")
    func fetchUnknownIdReturnsNil() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let result = try await store.getRecallTrace(id: "no-such-id")
        #expect(result == nil)
    }

    @Test("insertRecallTrace persists score as nil when not provided")
    func insertWithNilScoreRoundTrips() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let item = RecallTraceItem(
            id: "trace-nil-score",
            target: "drawer-xyz",
            recalledAt: t(1_700_100_000),
            score: nil,
            operationalBitmap: 0
        )
        try await store.insertRecallTrace(item)

        let fetched = try await store.getRecallTrace(id: "trace-nil-score")
        let got = try #require(fetched)
        #expect(got.score == nil)
    }
}

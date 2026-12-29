// RecallTraceItemTests+RecallTraceSince.swift: the recallTraceSince tests (§ 5) of RecallTraceItemTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension RecallTraceItemTests {

    // MARK: - § 5  recallTraceSince

    @Test("recallTraceSince returns rows at-or-after the given timestamp")
    func recallTraceSinceFilters() async throws {
        let (store, url) = try await TestStorage.makeStore()

        // Insert three rows with distinct timestamps.
        let early  = t(1_000)
        let mid    = t(2_000)
        let late   = t(3_000)

        for (idx, ts) in [(1, early), (2, mid), (3, late)] {
            let item = RecallTraceItem(
                id: "trace-\(idx)",
                target: "drawer-\(idx)",
                recalledAt: ts
            )
            try await store.insertRecallTrace(item)
        }

        // Query from mid onwards — should return trace-2 and trace-3.
        let results = try await store.recallTraceSince(mid)
        #expect(results.count == 2)
        let ids = Set(results.map(\.id))
        #expect(ids.contains("trace-2"))
        #expect(ids.contains("trace-3"))
        #expect(!ids.contains("trace-1"))
    }

    @Test("recallTraceSince returns rows in ascending recalledAt order")
    func recallTraceSinceAscendingOrder() async throws {
        let (store, url) = try await TestStorage.makeStore()

        // Insert in reverse order to exercise the ORDER BY.
        for epoch in [3_000.0, 1_000.0, 2_000.0] {
            let item = RecallTraceItem(
                id: "trace-\(Int(epoch))",
                target: "drawer-x",
                recalledAt: t(epoch)
            )
            try await store.insertRecallTrace(item)
        }

        let results = try await store.recallTraceSince(t(0))
        #expect(results.count == 3)
        // Each successive row must not be earlier than the one before.
        for i in 0..<(results.count - 1) {
            #expect(results[i].recalledAt <= results[i + 1].recalledAt)
        }
    }

    @Test("recallTraceSince returns empty array when no rows match")
    func recallTraceSinceEmptyResult() async throws {
        let (store, url) = try await TestStorage.makeStore()

        let item = RecallTraceItem(
            id: "trace-old",
            target: "drawer-x",
            recalledAt: t(1_000)
        )
        try await store.insertRecallTrace(item)

        // Query from the far future — should find nothing.
        let results = try await store.recallTraceSince(t(9_999_999_999))
        #expect(results.isEmpty)
    }
}

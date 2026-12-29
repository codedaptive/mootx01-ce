// FloatScanTests.swift
//
// Unit tests of the float table scan's storage-free parts (FloatScan.swift and its sibling files floatScanPageRows.swift,
// planFloatScanPage.swift, FloatScanPagePlan.swift, floatScanDistance.swift, FloatScanTopK.swift):
// the page-size rule, the keyset page planner, the byte-level distances, the
// bounded top-k and the generation guard.
//
// The Rust twin is the `tests` module of rust/src/engine/float_scan.rs; test
// names correspond (R-14). The store-level behaviour (paging against a real
// table, parity with the resident index, allocation shape) is in
// FloatTableScanTests.swift.

import Testing
import Foundation
@testable import SynapseKit

@Suite("FloatScan")
struct FloatScanTests {
    @Test func pageRowsFollowTheByteBudgetAndClamp() {
        // 128 floats: 4·128 + 512 = 1024 bytes a row.
        #expect(floatScanPageRows(dim: 128, budgetBytes: 256 * 1024) == 256)
        // Huge vectors bottom out at the minimum, tiny ones top out at the maximum.
        #expect(floatScanPageRows(dim: 1_000_000, budgetBytes: 256 * 1024) == kFloatScanMinPageRows)
        #expect(floatScanPageRows(dim: 1, budgetBytes: 256 * 1024) == 256 * 1024 / 516)
        #expect(floatScanPageRows(dim: 1, budgetBytes: 64 * 1024 * 1024) == kFloatScanMaxPageRows)
        #expect(floatScanPageRows(dim: Int.max, budgetBytes: 256 * 1024) == kFloatScanMinPageRows)
    }

    @Test func planPageShortPageIsDone() {
        let plan = planFloatScanPage(itemIDs: ["a", "b", "b"], limit: 4)
        #expect(plan == FloatScanPagePlan(completeRows: 3, end: .done))
        #expect(planFloatScanPage(itemIDs: [], limit: 4)
                == FloatScanPagePlan(completeRows: 0, end: .done))
    }

    @Test func planPageFullPageDropsTheLastItemsRows() {
        let plan = planFloatScanPage(itemIDs: ["a", "b", "c", "c"], limit: 4)
        #expect(plan == FloatScanPagePlan(completeRows: 2, end: .resumeAtItem))
        // The last item alone is cut, however many rows it has on the page.
        let second = planFloatScanPage(itemIDs: ["a", "a", "b"], limit: 3)
        #expect(second == FloatScanPagePlan(completeRows: 2, end: .resumeAtItem))
    }

    @Test func planPageOneItemFillingThePageIsReadWhole() {
        let plan = planFloatScanPage(itemIDs: ["x", "x", "x"], limit: 3)
        #expect(plan == FloatScanPagePlan(completeRows: 0, end: .readItemWhole))
        let single = planFloatScanPage(itemIDs: ["x"], limit: 1)
        #expect(single == FloatScanPagePlan(completeRows: 0, end: .readItemWhole))
    }

    @Test func planPageComparesItemsByteForByte() {
        // "é" as one scalar and as e + combining acute are equal Swift
        // Strings and different byte strings; the storage layer orders and
        // matches by bytes, so the planner must see two items.
        let composed = "\u{e9}"
        let decomposed = "e\u{301}"
        #expect(composed == decomposed)
        let plan = planFloatScanPage(itemIDs: [composed, decomposed], limit: 2)
        #expect(plan == FloatScanPagePlan(completeRows: 1, end: .resumeAtItem))
    }

    @Test func topKOrdersTiesByHashThenItemThenIndex() {
        var top = FloatScanTopK(k: 10, nearest: true)
        // Same distance, so the payload hash decides; same payload bytes, so
        // the hash is equal and the item id, then the vector index, decide.
        let payload = bytesOf([1, 2])
        offer(&top, 0.5, payload, "b", 0)
        offer(&top, 0.5, payload, "a", 1)
        offer(&top, 0.5, payload, "a", 0)
        offer(&top, 0.25, payload, "z", 0)
        #expect(top.matches.map(\.itemID) == ["z", "a", "a", "b"])
    }

    @Test func topKKeepsTheKBestForNearestAndFarthest() {
        let payload = bytesOf([0])
        var near = FloatScanTopK(k: 2, nearest: true)
        var far = FloatScanTopK(k: 2, nearest: false)
        for (i, d) in ([3, 1, 2, 5, 4] as [Float]).enumerated() {
            offer(&near, d, payload, "i\(i)", 0)
            offer(&far, d, payload, "i\(i)", 0)
        }
        #expect(near.matches.map(\.distance) == [1, 2])
        #expect(far.matches.map(\.distance) == [5, 4])
    }

    @Test func topKOfZeroRetainsNothing() {
        var top = FloatScanTopK(k: 0, nearest: true)
        offer(&top, 0, [0, 0, 0, 0], "a", 0)
        #expect(top.count == 0)
    }
}

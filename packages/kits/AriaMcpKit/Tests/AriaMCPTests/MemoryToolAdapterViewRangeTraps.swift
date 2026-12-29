// MemoryToolAdapterViewRangeTraps.swift
//
// The four view_range vectors that could trap the runner. A Swift trap ends the whole
// test process, so this suite is serialized and kept apart from MemoryToolAdapterDefectsTests.

import Testing
@testable import AriaMCP

/// The four view_range vectors that could trap the runner.
/// Each must reply without trapping.
@Suite("Anthropic memory tool view_range traps",
       .serialized)
struct MemoryToolAdapterViewRangeTraps {

    @Test("view_range string \"1,-5\" replies with the empty slice")
    func viewRangeTrapStringOneToMinusFive() async throws {
        try await MemoryToolAdapterDefectsTests().checkViewRange(
            label: "string \"1,-5\"", .string("1,-5"), refused: false,
            expected: MemoryToolAdapterDefectsTests.header6)
    }

    @Test("view_range array [1,-5] replies with the empty slice")
    func viewRangeTrapArrayOneToMinusFive() async throws {
        try await MemoryToolAdapterDefectsTests().checkViewRange(
            label: "array [1,-5]", .array([.integer(1), .integer(-5)]),
            refused: false, expected: MemoryToolAdapterDefectsTests.header6)
    }

    @Test("view_range array [10,\"x\"] is refused as non-integer")
    func viewRangeTrapArrayNonIntegerEnd() async throws {
        try await MemoryToolAdapterDefectsTests().checkViewRange(
            label: "array [10,\"x\"]", .array([.integer(10), .string("x")]),
            refused: true, expected: MemoryToolAdapterDefectsTests.refusedRange)
    }

    @Test("view_range array [Int64.max, -1] shows the whole file")
    func viewRangeTrapArrayMaxStart() async throws {
        try await MemoryToolAdapterDefectsTests().checkViewRange(
            label: "array [Int64.max, -1]", .array([.integer(Int64.max), .integer(-1)]),
            refused: false, expected: MemoryToolAdapterDefectsTests.whole6)
    }
}

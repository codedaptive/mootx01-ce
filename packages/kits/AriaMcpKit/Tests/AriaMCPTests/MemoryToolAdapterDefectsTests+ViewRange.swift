// MemoryToolAdapterDefectsTests+ViewRange.swift
//
// view_range vectors that cannot trap, and the advertised view_range schema. The vectors
// that could trap are in MemoryToolAdapterViewRangeTraps.swift.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - view_range

    /// One view_range vector: the argument as a JSON value, whether it is refused,
    /// and the exact reply text.
    struct ViewRangeCase: Sendable, CustomTestStringConvertible {
        let label: String
        let viewRange: JSONValue
        let refused: Bool
        let expected: String
        var testDescription: String { label }
    }

    /// Every view_range vector except the four that could trap.
    /// The four that trap are the viewRangeTrap tests in MemoryToolAdapterViewRangeTraps.swift.
    static let viewRangeVectors: [ViewRangeCase] = [
        ViewRangeCase(label: "string \"3,2\" is an empty slice",
                      viewRange: .string("3,2"), refused: false,
                      expected: MemoryToolAdapterDefectsTests.header6),
        ViewRangeCase(label: "string \"2,3\" shows lines 2 to 3",
                      viewRange: .string("2,3"), refused: false,
                      expected: MemoryToolAdapterDefectsTests.lines23),
        ViewRangeCase(label: "string \"4,-1\" shows the whole file (start past end)",
                      viewRange: .string("4,-1"), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
        ViewRangeCase(label: "string \"10,x\" is refused as non-integer",
                      viewRange: .string("10,x"), refused: true,
                      expected: MemoryToolAdapterDefectsTests.refusedRange),
        ViewRangeCase(label: "string \"1,\" is refused as non-integer",
                      viewRange: .string("1,"), refused: true,
                      expected: MemoryToolAdapterDefectsTests.refusedRange),
        ViewRangeCase(label: "string \",2\" is refused as non-integer",
                      viewRange: .string(",2"), refused: true,
                      expected: MemoryToolAdapterDefectsTests.refusedRange),
        ViewRangeCase(label: "string \"5\" (one part) shows the whole file",
                      viewRange: .string("5"), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
        ViewRangeCase(label: "array [3,2] is an empty slice",
                      viewRange: .array([.integer(3), .integer(2)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.header6),
        ViewRangeCase(label: "array [2,3] shows lines 2 to 3",
                      viewRange: .array([.integer(2), .integer(3)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.lines23),
        ViewRangeCase(label: "array [2,-1] shows lines 2 to 3",
                      viewRange: .array([.integer(2), .integer(-1)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.lines23),
        ViewRangeCase(label: "array [4,-1] shows the whole file (start past end)",
                      viewRange: .array([.integer(4), .integer(-1)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
        ViewRangeCase(label: "array [1, Int64.max] shows the whole file",
                      viewRange: .array([.integer(1), .integer(Int64.max)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
        ViewRangeCase(label: "array [1.0, 2] is refused as non-integer",
                      viewRange: .array([.double(1.0), .integer(2)]), refused: true,
                      expected: MemoryToolAdapterDefectsTests.refusedRange),
        ViewRangeCase(label: "array [1] (one element) shows the whole file",
                      viewRange: .array([.integer(1)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
        ViewRangeCase(label: "array [1,2,3] (three elements) shows the whole file",
                      viewRange: .array([.integer(1), .integer(2), .integer(3)]), refused: false,
                      expected: MemoryToolAdapterDefectsTests.whole6),
    ]

    /// Create /memories/t.txt holding "a\nb\nc", then check one view_range reply:
    /// the isError flag and the exact text.
    func checkViewRange(
        label: String, _ viewRange: JSONValue, refused: Bool, expected: String
    ) async throws {
        let (_, _, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/t.txt", body: "a\nb\nc")
        let result = try await view(dispatcher, path: "/memories/t.txt", viewRange: viewRange)
        let isError = result.objectValue?["isError"]
        #expect(isError == .bool(refused),
                "\(label): isError should be \(refused); got \(String(describing: isError))")
        #expect(text(of: result) == expected, "\(label): got: \(text(of: result))")
    }

    @Test("view_range vectors that did not trap the runner before the SRV-4 fix",
          arguments: MemoryToolAdapterDefectsTests.viewRangeVectors)
    func viewRangeReply(_ c: ViewRangeCase) async throws {
        try await checkViewRange(label: c.label, c.viewRange, refused: c.refused, expected: c.expected)
    }

    // MARK: - Advertised schema

    /// The memory tool advertises view_range as a string or an integer pair, and
    /// the adapter parses both forms. This pins the exact schema object.
    @Test("memory inputSchema view_range is the contract object exactly")
    func viewRangeSchemaIsContractObject() {
        let schema = ToolProjection.memoryTool().inputSchema
        let viewRange = schema.objectValue?["properties"]?.objectValue?["view_range"]
        let contract: JSONValue = .object([
            "type": .array([.string("string"), .string("array")]),
            "items": .object(["type": .string("integer")]),
            "minItems": .integer(2),
            "maxItems": .integer(2),
            "description": .string(
                "Optional line range for view: a 'start,end' string or a [start, end] integer pair. "
                + "1-based; end -1 means end of file."),
        ])
        #expect(viewRange == contract, "view_range schema: \(String(describing: viewRange))")
    }
}

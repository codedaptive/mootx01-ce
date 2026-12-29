// InMemoryNumericComparisonTests+UnchangedAnswers.swift
//
// InMemoryNumericComparisonTests: the answers the numeric comparison leaves unchanged:
// upsert conflicts, nested arrays, and the NULL, `like` and bitmask tests
// beside a NaN. The suite and its fixtures are in InMemoryNumericComparisonTests.swift.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryNumericComparisonTests {

    /// An upsert conflicts on stored equality, so an integer 1 and a float 1.0
    /// stay two rows, and an upsert of the integer 1 updates only the integer
    /// row. A predicate compares numerically, so `eq` on either spelling of 1
    /// matches both rows.
    @Test func mixedNumericUpsertKeepsStoredEquality() async throws {
        let storage = try await openStorage(columns: [.text("id"), .int("k", nullable: true), .text("s", nullable: true)])
        _ = try await storage.rowStore.upsert(
            table: numericTableName, values: ["id": .text("a"), "k": .int(1), "s": .text("first")], conflictColumns: ["k"]
        )
        _ = try await storage.rowStore.upsert(
            table: numericTableName, values: ["id": .text("b"), "k": .float(1.0), "s": .text("second")], conflictColumns: ["k"]
        )
        let rowCount = try await storage.rowStore.count(table: numericTableName, where: nil)
        #expect(rowCount == 2, "int 1 and float 1.0 upsert as two rows; got \(rowCount)")
        #expect(try await ids(storage, .eq(numericCol("k"), .int(1))) == ["a", "b"], "eq(k, int 1) matches the float 1.0 row too")
        #expect(try await ids(storage, .eq(numericCol("k"), .float(1.0))) == ["a", "b"], "eq(k, float 1.0) matches the int 1 row too")

        _ = try await storage.rowStore.upsert(
            table: numericTableName, values: ["id": .text("a"), "k": .int(1), "s": .text("again")], conflictColumns: ["k"]
        )
        let afterUpdate = try await storage.rowStore.count(table: numericTableName, where: nil)
        #expect(afterUpdate == 2, "an upsert of int 1 updates row a, not a third row; got \(afterUpdate)")
        #expect(try await ids(storage, .eq(numericCol("s"), .text("again"))) == ["a"], "row a took the update")
    }

    /// A nested array keeps its stored comparison: an integer 1 and a float 1.0
    /// in an array are incomparable, so `eq` is FALSE and `neq` is TRUE, and a
    /// NaN nested in an array is not promoted to UNKNOWN. The scalar column in
    /// the same rows does compare numerically, which is the change.
    @Test func nestedNumericArraysKeepStoredComparison() async throws {
        let fixture = try await makeFixture(
            columns: [.float("n", nullable: true), .json("a", nullable: true)],
            rows: [
                ["id": .text("x"), "n": .float(1.0), "a": .array([.int(1)])],
                ["id": .text("y"), "n": .float(2.0), "a": .array([.float(1.0)])],
                ["id": .text("z"), "n": .float(3.0), "a": .array([.float(.nan)])],
            ]
        )
        let a = numericCol("a")
        let cells = [
            cellPair("eq(a, [1.0])", .eq(a, .array([.float(1.0)])), ["y"], not: ["x", "z"]),
            cellPair("neq(a, [1.0])", .neq(a, .array([.float(1.0)])), ["x", "z"], not: ["y"]),
            cellPair("eq(a, [int 1])", .eq(a, .array([.int(1)])), ["x"], not: ["y", "z"]),
            cellPair("eq(a, [NaN])", .eq(a, .array([.float(.nan)])), [], not: ["x", "y", "z"]),
            cellPair("neq(a, [NaN])", .neq(a, .array([.float(.nan)])), ["x", "y", "z"], not: []),
            cellPair("eq(n, int 1) scalar", .eq(numericCol("n"), .int(1)), ["x"], not: ["y", "z"]),
            cellPair("eq(n, int 2) scalar", .eq(numericCol("n"), .int(2)), ["y"], not: ["x", "z"]),
        ].flatMap { $0 }
        try await expectCells(cells, in: fixture)
    }

    /// A NaN in the row changes only the comparisons on its column. The explicit
    /// NULL tests, `like` and the bitmask tests on the other columns of the same
    /// row keep their answers. The NaN row's `neq`, `not(eq)` and `gt` answers
    /// are the change.
    @Test func nanLeavesExplicitNullLikeAndBitmaskUnchanged() async throws {
        let fixture = try await makeFixture(
            columns: [.float("f", nullable: true), .text("s", nullable: true), .int("b", nullable: true)],
            rows: [
                ["id": .text("nan"), "f": .float(.nan), "s": .text("abc"), "b": .int(3)],
                ["id": .text("fin"), "f": .float(1.0), "s": .text("xyz"), "b": .int(4)],
                ["id": .text("nul"), "f": .null, "s": .null, "b": .null],
            ]
        )
        let f = numericCol("f")
        let s = numericCol("s")
        let b = numericCol("b")
        let cells = [
            cellPair("neq(f, 1.0)", .neq(f, .float(1.0)), [], not: ["fin"]),
            cellPair("eq(f, 1.0)", .eq(f, .float(1.0)), ["fin"], not: []),
            cellPair("gt(f, 0.5)", .gt(f, .float(0.5)), ["fin"], not: []),
            cellPair("eq(f, NULL)", .eq(f, .null), [], not: []),
            cellPair("neq(f, NULL)", .neq(f, .null), [], not: []),
            cellPair("in(f, [NULL])", .in(f, [.null]), [], not: []),
            cellPair("isNull(s)", .isNull(s), ["nul"], not: ["nan", "fin"]),
            cellPair("isNull(f) NaN is a value", .isNull(f), ["nul"], not: ["nan", "fin"]),
            cellPair("isNotNull(f) NaN is a value", .isNotNull(f), ["nan", "fin"], not: ["nul"]),
            cellPair("like(s, a%)", .like(s, "a%"), ["nan"], not: ["fin"]),
            cellPair("like(s, %)", .like(s, "%"), ["nan", "fin"], not: []),
            cellPair("bitmaskAll(b, 1)", .bitmaskAll(b, mask: 1), ["nan"], not: ["fin"]),
            cellPair("bitmaskAny(b, 4)", .bitmaskAny(b, mask: 4), ["fin"], not: ["nan"]),
            cellPair("bitmaskNone(b, 1)", .bitmaskNone(b, mask: 1), ["fin"], not: ["nan"]),
            cellPair("bitwiseEq(b, 0, mask 1)", .bitwiseEq(b, expected: 0, mask: 1), ["fin"], not: ["nan"]),
        ].flatMap { $0 }
        try await expectCells(cells, in: fixture)
    }
}

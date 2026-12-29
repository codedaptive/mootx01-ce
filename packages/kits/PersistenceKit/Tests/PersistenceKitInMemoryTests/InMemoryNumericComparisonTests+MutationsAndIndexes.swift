// InMemoryNumericComparisonTests+MutationsAndIndexes.swift
//
// InMemoryNumericComparisonTests: mutations and projection, `in`, and indexed
// candidates follow the numeric comparison. The suite and its fixtures are in InMemoryNumericComparisonTests.swift.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryNumericComparisonTests {

    /// Mutations and projection follow the numeric comparison. `count` and
    /// `update` and `delete` select the int 5 row for a float 5.0 operand, the
    /// NULL row stays UNKNOWN, and a projected query returns only the projected
    /// columns, from the row store and from a dataset. Each step has its own
    /// fixture, so one step's result does not carry into the next.
    @Test func numericMutationsAndProjection() async throws {
        let rows: [[String: TypedValue]] = [
            ["id": .text("a"), "v": .int(5), "s": .text("a")],
            ["id": .text("b"), "v": .int(7), "s": .text("b")],
            ["id": .text("c"), "v": .null, "s": .text("c")],
        ]
        let columns: [ColumnDeclaration] = [.int("v", nullable: true), .text("s", nullable: true)]
        let v = numericCol("v")

        let counted = try await makeFixture(columns: columns, rows: rows).storage
        let equal = try await counted.rowStore.count(table: numericTableName, where: .eq(v, .float(5.0)))
        #expect(equal == 1, "count eq(v, 5.0): a; got \(equal)")
        let unequal = try await counted.rowStore.count(table: numericTableName, where: .neq(v, .float(5.0)))
        #expect(unequal == 1, "count neq(v, 5.0): b only, a is equal and c UNKNOWN; got \(unequal)")

        let updated = try await makeFixture(columns: columns, rows: rows).storage
        let affected = try await updated.rowStore.update(
            table: numericTableName, values: ["s": .text("u")], where: .eq(v, .float(5.0))
        )
        #expect(affected == 1, "update eq(v, 5.0) touches a; got \(affected)")
        #expect(try await ids(updated, .eq(numericCol("s"), .text("u"))) == ["a"], "a holds the update")

        let inUpdated = try await makeFixture(columns: columns, rows: rows).storage
        let inAffected = try await inUpdated.rowStore.update(
            table: numericTableName, values: ["s": .text("w")], where: .in(v, [.float(7.0), .null])
        )
        #expect(inAffected == 1, "update in(v, [7.0, NULL]) touches b; got \(inAffected)")
        #expect(try await ids(inUpdated, .eq(numericCol("s"), .text("w"))) == ["b"], "b holds the update")

        let deleting = try await makeFixture(columns: columns, rows: rows).storage
        let removed = try await deleting.rowStore.delete(table: numericTableName, where: .lt(v, .float(6.0)))
        #expect(removed == 1, "delete lt(v, 6.0) removes a; got \(removed)")
        #expect(try await ids(deleting, .isTrue) == ["b", "c"], "b and the NULL row c remain")

        let projected = try await makeFixture(columns: columns, rows: rows)
        let queried = try await projected.storage.rowStore.query(
            table: numericTableName, where: .eq(v, .float(7.0)), orderBy: [], limit: nil, offset: nil, columns: ["id"]
        )
        #expect(rowIDs(queried) == ["b"], "row store projection: eq(v, 7.0) is b")
        #expect(queried.map { Set($0.values.keys) } == [["id"]], "row store projection keeps only id")
        let projectedDataset = try await projected.storage.datasetStore.queryRows(
            id: projected.dataset, predicate: .eq(v, .float(7.0)), orderBy: [], limit: nil, offset: nil, columns: ["id"]
        )
        #expect(rowIDs(projectedDataset) == ["b"], "dataset projection: eq(v, 7.0) is b")
        #expect(projectedDataset.map { Set($0.values.keys) } == [["id"]], "dataset projection keeps only id")
    }

    /// An `in` over numeric members: a matching member is TRUE even beside an
    /// UNKNOWN member, an UNKNOWN member alone is UNKNOWN, and an empty list is
    /// FALSE. A text column against a float member stays incomparable.
    @Test func numericInPreservesUnknown() async throws {
        let fixture = try await makeFixture(
            columns: [.float("f", nullable: true), .int("i", nullable: true), .text("s", nullable: true)],
            rows: [
                ["id": .text("five"), "f": .float(5.0), "i": .int(5), "s": .text("x")],
                ["id": .text("seven"), "f": .float(7.5), "i": .int(7), "s": .text("y")],
                ["id": .text("nul"), "f": .null, "i": .null, "s": .null],
            ]
        )
        let f = numericCol("f")
        let i = numericCol("i")
        let s = numericCol("s")
        let cells = [
            cellPair("in(i, [5.0])", .in(i, [.float(5.0)]), ["five"], not: ["seven"]),
            cellPair("in(f, [5, 7])", .in(f, [.int(5), .int(7)]), ["five"], not: ["seven"]),
            cellPair("in(i, [7.0, NULL])", .in(i, [.float(7.0), .null]), ["seven"], not: []),
            cellPair("in(i, [NULL, 5.0])", .in(i, [.null, .float(5.0)]), ["five"], not: []),
            cellPair("in(i, [NULL, 9.0])", .in(i, [.null, .float(9.0)]), [], not: []),
            cellPair("in(f, [7])", .in(f, [.int(7)]), [], not: ["five", "seven"]),
            cellPair("in(s, [1.0]) text column", .in(s, [.float(1.0)]), [], not: ["five", "seven"]),
            cellPair("in(f, [])", .in(f, []), [], not: ["five", "seven", "nul"]),
        ].flatMap { $0 }
        try await expectCells(cells, in: fixture)
    }

    /// On a declared index over `v` and `s`, a numeric predicate returns through
    /// the index what an unindexed store and the `.or` scan return. A numeric
    /// operand has no index key, so it scans, and an `and` the index on `s`
    /// answers still checks its numeric conjunct. The text key `id` stays
    /// text-only: a float operand on it matches nothing. An INT primary key
    /// has no key index, so its float operand scans and finds the integer rows.
    @Test func numericIndexedCandidatesMatchScan() async throws {
        let rows: [[String: TypedValue]] = [
            ["id": .text("a"), "v": .int(5), "s": .text("x")],
            ["id": .text("b"), "v": .int(7), "s": .text("y")],
            ["id": .text("c"), "v": .null, "s": .text("x")],
            ["id": .text("d"), "s": .text("y")],
        ]
        let columns: [ColumnDeclaration] = [.int("v", nullable: true), .text("s", nullable: true)]
        let indices = [
            IndexDeclaration(name: "ix_m_v", table: numericTableName, columns: ["v"]),
            IndexDeclaration(name: "ix_m_s", table: numericTableName, columns: ["s"]),
        ]
        let indexed = try await makeFixture(columns: columns, rows: rows, indices: indices).storage
        let plain = try await makeFixture(columns: columns, rows: rows).storage
        let v = numericCol("v")
        let s = numericCol("s")
        let id = numericCol("id")
        let cases: [(name: String, predicate: StoragePredicate, expected: Set<String>)] = [
            ("eq(v, 5.0)", .eq(v, .float(5.0)), ["a"]),
            ("eq(v, 7.0)", .eq(v, .float(7.0)), ["b"]),
            ("eq(v, 5.5)", .eq(v, .float(5.5)), []),
            ("in(v, [5.0, 7])", .in(v, [.float(5.0), .int(7)]), ["a", "b"]),
            ("in(v, [5.0, NULL])", .in(v, [.float(5.0), .null]), ["a"]),
            ("and(in(s, [x]), eq(v, 5.0))", .and([.in(s, [.text("x")]), .eq(v, .float(5.0))]), ["a"]),
            ("and(eq(v, 5.0), eq(s, x))", .and([.eq(v, .float(5.0)), .eq(s, .text("x"))]), ["a"]),
            ("and(gte(v, 6.0), eq(s, y))", .and([.gte(v, .float(6.0)), .eq(s, .text("y"))]), ["b"]),
            ("eq(s, x) text control", .eq(s, .text("x")), ["a", "c"]),
            ("eq(v, 5) int control", .eq(v, .int(5)), ["a"]),
            ("eq(id, 1.0) float on text key", .eq(id, .float(1.0)), []),
            ("eq(id, a) text key control", .eq(id, .text("a")), ["a"]),
        ]
        for (name, predicate, expected) in cases {
            let viaIndex = try await ids(indexed, predicate)
            let viaPlain = try await ids(plain, predicate)
            let viaScan = try await ids(indexed, .or([predicate]))
            #expect(viaIndex == expected, "indexed \(name): expected \(expected.sorted()), got \(viaIndex.sorted())")
            #expect(viaIndex == viaPlain, "indexed and unindexed stores differ for \(name)")
            #expect(viaIndex == viaScan, "index and scan differ for \(name)")
        }

        // The numeric key fallback: an INT primary key `k`, separate from the
        // text `id` that names each row. A float operand on it scans, as the
        // `.or` form does, and matches the same rows as the integer operand.
        let keyed = try await makeFixture(
            columns: [.text("id")],
            rows: [
                ["id": .text("p"), "k": .int(1)],
                ["id": .text("q"), "k": .int(2)],
                ["id": .text("r"), "k": .int(3)],
            ],
            key: .int("k")
        )
        let key = numericCol("k")
        let keyedCells = [
            cellPair("eq(k, 1.0) float on int key", .eq(key, .float(1.0)), ["p"], not: ["q", "r"]),
            cellPair("eq(k, 1) int control", .eq(key, .int(1)), ["p"], not: ["q", "r"]),
            cellPair("eq(k, 1.5)", .eq(key, .float(1.5)), [], not: ["p", "q", "r"]),
            cellPair("in(k, [2.0, 3])", .in(key, [.float(2.0), .int(3)]), ["q", "r"], not: ["p"]),
            cellPair("lt(k, 2.5)", .lt(key, .float(2.5)), ["p", "q"], not: ["r"]),
            cellPair("gte(k, 2.0)", .gte(key, .float(2.0)), ["q", "r"], not: ["p"]),
            cellPair("forced scan or(eq(k, 1.0))", .or([.eq(key, .float(1.0))]), ["p"], not: ["q", "r"]),
        ].flatMap { $0 }
        try await expectCells(keyedCells, in: keyed)
    }
}

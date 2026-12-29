// NumericCellBuilderFixtures.swift
//
// The cell builders of InMemoryNumericComparisonTests: the operator cells for one
// relation, the NaN cells for one pair, and the id reader they share.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

/// The ids of `rows`, which all carry a text `id`.
func rowIDs(_ rows: [StorageRow]) -> Set<String> {
    Set(rows.compactMap { row in
        if case .text(let id)? = row.values["id"] { return id }
        return nil
    })
}

/// A predicate and its `not`, with the ids each must match. A row UNKNOWN for
/// the predicate is in neither set, which keeps UNKNOWN apart from FALSE.
func cellPair(
    _ name: String, _ predicate: StoragePredicate, _ expected: Set<String>, not notExpected: Set<String>
) -> [NumericCell] {
    [
        NumericCell(name: name, predicate: predicate, expected: expected),
        NumericCell(name: "not(\(name))", predicate: .not(predicate), expected: notExpected),
    ]
}

/// The six scalar operators and `in`, each with its `not`, over one column and
/// one operand. The row `r` holds the column value, which compares with the
/// operand as `relation` says.
func relationCells(_ column: Column, _ operand: TypedValue, relation: Int) -> [NumericCell] {
    let leaves: [(name: String, predicate: StoragePredicate, matched: Bool)] = [
        ("eq", .eq(column, operand), relation == 0),
        ("neq", .neq(column, operand), relation != 0),
        ("lt", .lt(column, operand), relation < 0),
        ("lte", .lte(column, operand), relation <= 0),
        ("gt", .gt(column, operand), relation > 0),
        ("gte", .gte(column, operand), relation >= 0),
        ("in", .in(column, [operand]), relation == 0),
    ]
    return leaves.flatMap { leaf in
        cellPair(leaf.name, leaf.predicate, leaf.matched ? ["r"] : [], not: leaf.matched ? [] : ["r"])
    }
}

/// The cells over the NaN fixture: `nan` holds the row NaN in `f` and 5 in `i`,
/// `fin` holds 1.0 in `f` and 7 in `i`, and `nul` holds NULL in both. The
/// operand and the `in` members hold the pair's operand NaN.
func nanCells(_ pair: NaNPair) -> [NumericCell] {
    let f = numericCol("f")
    let i = numericCol("i")
    let nan = TypedValue.float(pair.other)
    let every: Set<String> = ["nan", "fin", "nul"]
    return [
        // Every comparison with a NaN is UNKNOWN, on either side.
        cellPair("eq(f, 1.0)", .eq(f, .float(1.0)), ["fin"], not: []),
        cellPair("neq(f, 1.0)", .neq(f, .float(1.0)), [], not: ["fin"]),
        cellPair("lt(f, 2.0)", .lt(f, .float(2.0)), ["fin"], not: []),
        cellPair("lte(f, 1.0)", .lte(f, .float(1.0)), ["fin"], not: []),
        cellPair("gt(f, 0.5)", .gt(f, .float(0.5)), ["fin"], not: []),
        cellPair("gte(f, 1.0)", .gte(f, .float(1.0)), ["fin"], not: []),
        cellPair("eq(f, 1) int operand", .eq(f, .int(1)), ["fin"], not: []),
        cellPair("eq(f, NaN)", .eq(f, nan), [], not: []),
        cellPair("neq(f, NaN)", .neq(f, nan), [], not: []),
        cellPair("lt(f, NaN)", .lt(f, nan), [], not: []),
        cellPair("lte(f, NaN)", .lte(f, nan), [], not: []),
        cellPair("gt(f, NaN)", .gt(f, nan), [], not: []),
        cellPair("gte(f, NaN)", .gte(f, nan), [], not: []),
        cellPair("eq(i, 5)", .eq(i, .int(5)), ["nan"], not: ["fin"]),
        cellPair("eq(i, 5.0)", .eq(i, .float(5.0)), ["nan"], not: ["fin"]),
        cellPair("eq(i, NaN)", .eq(i, nan), [], not: []),
        cellPair("lt(i, NaN)", .lt(i, nan), [], not: []),
        cellPair("gte(i, NaN)", .gte(i, nan), [], not: []),
        // A NaN member is UNKNOWN; a matching member beside it is TRUE.
        cellPair("in(f, [NaN])", .in(f, [nan]), [], not: []),
        cellPair("in(i, [NaN])", .in(i, [nan]), [], not: []),
        cellPair("in(f, [1.0, NaN])", .in(f, [.float(1.0), nan]), ["fin"], not: []),
        cellPair("in(i, [NaN, 5])", .in(i, [nan, .int(5)]), ["nan"], not: []),
        cellPair("in(f, [NaN, 2.0])", .in(f, [nan, .float(2.0)]), [], not: []),
        // An empty list is FALSE on every row, a NaN or a NULL one included.
        cellPair("in(f, [])", .in(f, []), [], not: every),
        cellPair("in(i, [])", .in(i, []), [], not: every),
        // The connectives compose the UNKNOWN as S-233 does.
        cellPair("and(eq(f, NaN), isTrue)", .and([.eq(f, nan), .isTrue]), [], not: []),
        cellPair("or(eq(f, NaN), isTrue)", .or([.eq(f, nan), .isTrue]), every, not: []),
        cellPair("and(eq(f, NaN), isFalse)", .and([.eq(f, nan), .isFalse]), [], not: every),
        cellPair("or(neq(f, NaN), isFalse)", .or([.neq(f, nan), .isFalse]), [], not: []),
        cellPair("or(eq(f, NaN), eq(f, 1.0))", .or([.eq(f, nan), .eq(f, .float(1.0))]), ["fin"], not: []),
        cellPair("and(eq(i, 5), eq(f, NaN))", .and([.eq(i, .int(5)), .eq(f, nan)]), [], not: ["fin"]),
        cellPair("literal(eq(f, NaN))", .literal(.eq(f, nan)), [], not: []),
        cellPair("not(not(eq(f, NaN)))", .not(.not(.eq(f, nan))), [], not: []),
        // An explicit NULL operand or member stays UNKNOWN too.
        cellPair("eq(f, NULL)", .eq(f, .null), [], not: []),
        cellPair("neq(f, NULL)", .neq(f, .null), [], not: []),
        cellPair("in(f, [NULL])", .in(f, [.null]), [], not: []),
        // The null tests read a NaN as a value: not NULL, so not absent either.
        cellPair("isNull(f)", .isNull(f), ["nul"], not: ["nan", "fin"]),
        cellPair("isNotNull(f)", .isNotNull(f), ["nan", "fin"], not: ["nul"]),
    ].flatMap { $0 }
}

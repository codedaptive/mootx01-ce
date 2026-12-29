// NullSemanticsCellFixtures.swift
//
// The cells InMemoryNullSemanticsTests runs on the row store and the dataset store:
// the operator matrix (gate 1) and the compositions (gates 2 and 3).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

/// Gate 1: each operator against the absent column, the stored NULL, a NULL
/// operand and a non-null value, each with its `not`. The absent (`ab`) and
/// stored-NULL (`sn`) rows are UNKNOWN for every comparison, `like` and
/// bitmask leaf and every `in` over a non-empty list, so they appear in
/// neither set of the pair. The exceptions select or exclude them by design:
/// `in(v, [])` is FALSE on every row, so its `not` selects all four; the null
/// tests and the constants are never UNKNOWN, so `not` flips them on every
/// row (`isNull` selects `sn` and `ab`, `isNotNull` excludes them, `isTrue`
/// selects every row, `isFalse` none).
let matrixCells: [NullCell] = [
    // eq, on the INT column `v` and the TEXT column `s`
    both("eq(v, 5)", .eq(nullsCol("v"), .int(5)), ["n1"], not: ["n2"]),
    both("eq(v, 6) no row holds 6", .eq(nullsCol("v"), .int(6)), [], not: ["n1", "n2"]),
    both("eq(v, NULL)", .eq(nullsCol("v"), .null), [], not: []),
    both("eq(s, abc) text column", .eq(nullsCol("s"), .text("abc")), ["n1"], not: ["n2"]),
    both("eq(s, NULL) text column", .eq(nullsCol("s"), .null), [], not: []),
    // neq
    both("neq(v, 5)", .neq(nullsCol("v"), .int(5)), ["n2"], not: ["n1"]),
    both("neq(v, NULL)", .neq(nullsCol("v"), .null), [], not: []),
    both("neq(s, abc) text column", .neq(nullsCol("s"), .text("abc")), ["n2"], not: ["n1"]),
    both("neq(s, NULL) text column", .neq(nullsCol("s"), .null), [], not: []),
    // An operand of an incompatible non-null type keeps its two-valued result
    // on non-null rows (neq is TRUE there, eq FALSE); the NULL rows stay UNKNOWN.
    // The non-null rows hold InMemory's current result, not SQLite's (see the
    // file header).
    both("neq(v, text 5) incompatible type", .neq(nullsCol("v"), .text("5")), ["n1", "n2"], not: []),
    both("eq(v, text 5) incompatible type", .eq(nullsCol("v"), .text("5")), [], not: ["n1", "n2"]),
    // lt
    both("lt(v, 6)", .lt(nullsCol("v"), .int(6)), ["n1"], not: ["n2"]),
    both("lt(v, NULL)", .lt(nullsCol("v"), .null), [], not: []),
    // lte
    both("lte(v, 5)", .lte(nullsCol("v"), .int(5)), ["n1"], not: ["n2"]),
    both("lte(v, NULL)", .lte(nullsCol("v"), .null), [], not: []),
    // gt
    both("gt(v, 5)", .gt(nullsCol("v"), .int(5)), ["n2"], not: ["n1"]),
    both("gt(v, NULL)", .gt(nullsCol("v"), .null), [], not: []),
    // gte
    both("gte(v, 5)", .gte(nullsCol("v"), .int(5)), ["n1", "n2"], not: []),
    both("gte(v, 6)", .gte(nullsCol("v"), .int(6)), ["n2"], not: ["n1"]),
    both("gte(v, NULL)", .gte(nullsCol("v"), .null), [], not: []),
    // in. An empty list is FALSE on every row, a NULL one included (SQLite
    // `x IN ()` is false; the SQLite compilers render it `1=0` and the
    // PostgreSQL compilers `FALSE`), so its `not` matches every row.
    both("in(v, [5])", .in(nullsCol("v"), [.int(5)]), ["n1"], not: ["n2"]),
    both("in(v, [6]) no row holds 6", .in(nullsCol("v"), [.int(6)]), [], not: ["n1", "n2"]),
    both("in(v, [])", .in(nullsCol("v"), []), [], not: allRows),
    both("in(v, [NULL])", .in(nullsCol("v"), [.null]), [], not: []),
    both("in(s, [abc]) text column", .in(nullsCol("s"), [.text("abc")]), ["n1"], not: ["n2"]),
    // like
    both("like(s, a%)", .like(nullsCol("s"), "a%"), ["n1"], not: ["n2"]),
    both("like(s, %)", .like(nullsCol("s"), "%"), ["n1", "n2"], not: []),
    // bitmaskAll: b & 1 == 1 holds for 3, not for 4.
    both("bitmaskAll(b, 1)", .bitmaskAll(nullsCol("b"), mask: 1), ["n1"], not: ["n2"]),
    // bitmaskAny: b & 4 != 0 holds for 4, not for 3.
    both("bitmaskAny(b, 4)", .bitmaskAny(nullsCol("b"), mask: 4), ["n2"], not: ["n1"]),
    // bitmaskNone: b & 1 == 0 holds for 4, not for 3.
    both("bitmaskNone(b, 1)", .bitmaskNone(nullsCol("b"), mask: 1), ["n2"], not: ["n1"]),
    // bitwiseEq: b & 1 == 0 holds for 4, not for 3.
    both("bitwiseEq(b, 0, mask 1)", .bitwiseEq(nullsCol("b"), expected: 0, mask: 1), ["n2"], not: ["n1"]),
    // The null tests and constants are never UNKNOWN: an absent column and a
    // stored NULL both read as NULL.
    both("isNull(v)", .isNull(nullsCol("v")), ["sn", "ab"], not: ["n1", "n2"]),
    both("isNotNull(v)", .isNotNull(nullsCol("v")), ["n1", "n2"], not: ["sn", "ab"]),
    both("isText(s)", .isText(nullsCol("s")), ["n1", "n2"], not: ["sn", "ab"]),
    both("isNull(s) text column", .isNull(nullsCol("s")), ["sn", "ab"], not: ["n1", "n2"]),
    both("isNotNull(s) text column", .isNotNull(nullsCol("s")), ["n1", "n2"], not: ["sn", "ab"]),
    both("isTrue", .isTrue, allRows, not: []),
    both("isFalse", .isFalse, [], not: allRows),
].flatMap { $0 }

/// Gates 2 and 3: an `in` list holding NULL, and the three-valued connectives
/// over an UNKNOWN leaf on the NULL rows (`sn`, `ab`).
let compositionCells: [NullCell] = [
    // in with a NULL member: TRUE where a non-null member equals the value,
    // UNKNOWN otherwise; never TRUE on a NULL row. n1 (5) is TRUE, so its
    // `not` is FALSE; n2 (7) is UNKNOWN by the NULL member. Nothing matches.
    NullCell(name: "in(v, [NULL, 5])", predicate: .in(nullsCol("v"), [.null, .int(5)]), expected: ["n1"]),
    NullCell(name: "not(in(v, [NULL, 5]))", predicate: .not(.in(nullsCol("v"), [.null, .int(5)])), expected: []),
    // n2 (7) is in the list, so not(TRUE) is FALSE; n1 (5) is UNKNOWN by the
    // NULL member; the NULL rows are UNKNOWN. Nothing matches.
    NullCell(name: "not(in(v, [7, NULL]))", predicate: .not(.in(nullsCol("v"), [.int(7), .null])), expected: []),
    // not over an UNKNOWN leaf stays UNKNOWN on the NULL rows, however deep.
    NullCell(name: "not(not(eq(v, 5)))", predicate: .not(.not(.eq(nullsCol("v"), .int(5)))), expected: ["n1"]),
    NullCell(name: "not(not(neq(v, 5)))", predicate: .not(.not(.neq(nullsCol("v"), .int(5)))), expected: ["n2"]),
    NullCell(name: "literal(neq(v, 5))", predicate: .literal(.neq(nullsCol("v"), .int(5))), expected: ["n2"]),
    NullCell(name: "not(literal(eq(v, 5)))", predicate: .not(.literal(.eq(nullsCol("v"), .int(5)))), expected: ["n2"]),
    // or(UNKNOWN, TRUE) is TRUE: the NULL rows match through isNull.
    NullCell(name: "or(eq(v, 5), isNull(v))", predicate: .or([.eq(nullsCol("v"), .int(5)), .isNull(nullsCol("v"))]),
             expected: ["n1", "sn", "ab"]),
    NullCell(name: "or(isNull(v), neq(v, 5))", predicate: .or([.isNull(nullsCol("v")), .neq(nullsCol("v"), .int(5))]),
             expected: ["n2", "sn", "ab"]),
    NullCell(name: "or(isTrue, neq(v, 5))", predicate: .or([.isTrue, .neq(nullsCol("v"), .int(5))]),
             expected: allRows),
    // or(UNKNOWN, FALSE) is UNKNOWN.
    NullCell(name: "or(neq(v, 5), isFalse)", predicate: .or([.neq(nullsCol("v"), .int(5)), .isFalse]), expected: ["n2"]),
    // On the NULL rows eq is UNKNOWN and isNotNull FALSE: the or is UNKNOWN, so
    // its negation is too. n1 and n2 are TRUE under the or.
    NullCell(name: "not(or(eq(v, 5), isNotNull(v)))",
             predicate: .not(.or([.eq(nullsCol("v"), .int(5)), .isNotNull(nullsCol("v"))])), expected: []),
    // and(TRUE, UNKNOWN) is UNKNOWN.
    NullCell(name: "and(isTrue, neq(v, 5))", predicate: .and([.isTrue, .neq(nullsCol("v"), .int(5))]), expected: ["n2"]),
    NullCell(name: "and(isNotNull(id), lt(v, 6))", predicate: .and([.isNotNull(nullsCol("id")), .lt(nullsCol("v"), .int(6))]),
             expected: ["n1"]),
    // and(FALSE, UNKNOWN) is FALSE, so its negation is TRUE on every row.
    NullCell(name: "not(and(isFalse, neq(v, 5)))", predicate: .not(.and([.isFalse, .neq(nullsCol("v"), .int(5))])),
             expected: allRows),
    NullCell(name: "not(and(eq(id, none), eq(v, 5)))",
             predicate: .not(.and([.eq(nullsCol("id"), .text("none")), .eq(nullsCol("v"), .int(5))])),
             expected: allRows),
    // On the NULL rows isNotNull is FALSE, so the and is FALSE and its
    // negation TRUE; n1 is TRUE under the and, n2 FALSE.
    NullCell(name: "not(and(isNotNull(v), eq(v, 5)))",
             predicate: .not(.and([.isNotNull(nullsCol("v")), .eq(nullsCol("v"), .int(5))])), expected: ["n2", "sn", "ab"]),
    // On the NULL rows isNull is TRUE and eq UNKNOWN: and(TRUE, UNKNOWN) is
    // UNKNOWN, so its negation is too. n1 and n2 are FALSE under the and.
    NullCell(name: "not(and(isNull(v), eq(v, 5)))",
             predicate: .not(.and([.isNull(nullsCol("v")), .eq(nullsCol("v"), .int(5))])), expected: ["n1", "n2"]),
    // not(or(UNKNOWN, FALSE)) is UNKNOWN on the NULL rows.
    NullCell(name: "not(or(eq(v, 5), isFalse))", predicate: .not(.or([.eq(nullsCol("v"), .int(5)), .isFalse])),
             expected: ["n2"]),
    NullCell(name: "not(or(neq(v, 5), isFalse))", predicate: .not(.or([.neq(nullsCol("v"), .int(5)), .isFalse])),
             expected: ["n1"]),
    // Empty conjunction is TRUE, empty disjunction FALSE.
    NullCell(name: "and([])", predicate: .and([]), expected: allRows),
    NullCell(name: "or([])", predicate: .or([]), expected: []),
]

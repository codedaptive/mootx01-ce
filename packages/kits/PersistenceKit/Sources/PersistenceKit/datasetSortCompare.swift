// datasetSortCompare.swift
//
// The dataset sort order (PERSISTENCEKIT_SPEC I-26): one total order over
// TypedValue, shared by every Swift dataset backend for the `appendRows`
// primary-key pre-sort, and by the InMemory backend for `queryRows` ORDER BY
// and `columnStats` min/max. Both ports sort the shared fixture
// Tests/Conformance/dataset_sort_order.tsv to the same order.
//
// Why total: a sort comparator that is not a strict weak order gives a
// result that depends on the input order and the sort algorithm. NaN (unordered against every number), values of
// different types, and a lossy int-to-float cast (2^53 + 1 as Double ties
// 2^53) would each break that.
//
// The rule:
//   1. NULL sorts first.
//   2. Values of different types order by type rank, the TypedValue
//      declaration order with int and float sharing one numeric rank:
//      null, bool, int|float, bitmap, text, blob, uuid, timestamp, json,
//      hlc, fingerprint, array.
//   3. Within a rank:
//      - numbers compare by exact value across int and float (no cast);
//        NaN sorts after every number, +inf included, and NaNs order among
//        themselves by their 64-bit pattern as an unsigned integer; numbers
//        of equal value order int first, then -0.0, then any other float,
//        so two values compare equal only when they are the same value;
//      - bool: false before true; bitmap: as Int64;
//      - text: UTF-8 byte order (SQLite BINARY collation);
//      - blob and json: byte order; uuid: its 16 bytes in order;
//      - timestamp: by instant (the float rule on the reference-date
//        interval, so even a NaN date keeps the order total);
//      - hlc: (physicalTime, logicalCount, nodeID);
//      - fingerprint: block0, block1, block2, block3 as UInt64;
//      - array: element by element with this same order, then the shorter
//        array first.
//
// SQLite and PostgreSQL dataset `queryRows` ORDER BY runs in SQL with the
// database's own ordering; this function does not govern it.

import Foundation
import SubstrateTypes

/// Three-way comparison of two TypedValues in the dataset sort order
/// (PERSISTENCEKIT_SPEC I-26). Returns -1 when `a` sorts before `b`, 1 when
/// after, 0 only when they are the same value. Total and deterministic for
/// every pair of values, NaN and mixed types included.
package func datasetSortCompare(_ a: TypedValue, _ b: TypedValue) -> Int {
    let rankA = datasetSortRank(a)
    let rankB = datasetSortRank(b)
    if rankA != rankB { return rankA < rankB ? -1 : 1 }
    switch (a, b) {
    case (.null, .null):
        return 0
    case (.bool(let x), .bool(let y)):
        return threeWay(x ? 1 : 0, y ? 1 : 0)
    case (.int(let x), .int(let y)):
        return threeWay(x, y)
    case (.int(let x), .float(let y)):
        return compareIntToFloat(x, y)
    case (.float(let x), .int(let y)):
        return -compareIntToFloat(y, x)
    case (.float(let x), .float(let y)):
        return compareFloats(x, y)
    case (.bitmap(let x), .bitmap(let y)):
        return threeWay(x, y)
    case (.text(let x), .text(let y)):
        // UTF-8 bytes, not Swift String `<` (Unicode-canonical): precomposed
        // and decomposed forms are different values in SQLite.
        return compareBytes(x.utf8, y.utf8)
    case (.blob(let x), .blob(let y)), (.json(let x), .json(let y)):
        return compareBytes(x, y)
    case (.uuid(let x), .uuid(let y)):
        return withUnsafeBytes(of: x.uuid) { xb in
            withUnsafeBytes(of: y.uuid) { yb in compareBytes(xb, yb) }
        }
    case (.timestamp(let x), .timestamp(let y)):
        return compareFloats(x.timeIntervalSinceReferenceDate, y.timeIntervalSinceReferenceDate)
    case (.hlc(let x), .hlc(let y)):
        // HLC's Comparable is (physicalTime, logicalCount, nodeID); the packed integer
        // is not in that order.
        return x == y ? 0 : (x < y ? -1 : 1)
    case (.fingerprint(let x), .fingerprint(let y)):
        for (bx, by) in [(x.block0, y.block0), (x.block1, y.block1),
                         (x.block2, y.block2), (x.block3, y.block3)] where bx != by {
            return bx < by ? -1 : 1
        }
        return 0
    case (.array(let xs), .array(let ys)):
        for (x, y) in zip(xs, ys) {
            let c = datasetSortCompare(x, y)
            if c != 0 { return c }
        }
        return threeWay(xs.count, ys.count)
    default:
        // Unreachable: equal ranks name the same case, or int and float,
        // and every such pair has an arm above.
        return 0
    }
}

/// Type rank of the dataset sort order: TypedValue declaration order, with
/// int and float sharing the numeric rank so numbers interleave by value.
private func datasetSortRank(_ v: TypedValue) -> Int {
    switch v {
    case .null: return 0
    case .bool: return 1
    case .int, .float: return 2
    case .bitmap: return 3
    case .text: return 4
    case .blob: return 5
    case .uuid: return 6
    case .timestamp: return 7
    case .json: return 8
    case .hlc: return 9
    case .fingerprint: return 10
    case .array: return 11
    }
}

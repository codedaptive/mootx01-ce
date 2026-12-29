// InMemoryKeyIndexTests+ScanEquivalence.swift
//
// InMemoryKeyIndexTests: key-shaped deletes agree with the scan. The harness is
// in Support/KeyIndexScanHarnessFixtures.swift and the tables these cases declare
// in Support/KeyIndexTableFixtures.swift; the suite and its fixtures are in
// InMemoryKeyIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryKeyIndexTests {

    // MARK: - Equivalence with the scan

    /// Text primary key: the delete names one row.
    @Test func textKeyEqualityMatchesTheScan() async throws {
        let rows = (0..<8).map { kvRow("k\($0)", Int64($0)) }
        let (indexed, scanned) = try await indexedAndScanned(
            idEquals("kv", .text("k3")),
            table: kvTable(), rows: rows, sentinel: kvSentinel()
        )
        #expect(indexed.removed == 1)
        expectSameOutcome(indexed, scanned)
    }

    /// A UUID-keyed row is deleted by the uppercase text of its UUID.
    @Test func uuidKeyIsDeletedByItsUppercaseTextOperand() async throws {
        let target = letteredUUID(0x01)
        let rows: [[String: TypedValue]] = [
            ["id": .uuid(target), "name": .text("a")],
            ["id": .uuid(letteredUUID(0x02)), "name": .text("b")],
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            .eq(Column(table: "items", name: "id"), .text(target.uuidString)),
            table: itemsTable(),
            rows: rows,
            sentinel: ["id": .uuid(letteredUUID(0x30)), "name": .text("sentinel")]
        )
        #expect(indexed.removed == 1)
        expectSameOutcome(indexed, scanned)
    }

    /// A TEXT-keyed row written as an uppercase UUID is deleted by a UUID operand.
    @Test func textKeyWrittenAsUppercaseUUIDIsDeletedByUUIDOperand() async throws {
        let target = letteredUUID(0x03)
        let rows: [[String: TypedValue]] = [
            ["id": .text(target.uuidString), "name": .text("a")],
            ["id": .text("other"), "name": .text("b")],
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            .eq(Column(table: "labels", name: "id"), .uuid(target)),
            table: labelsTable(),
            rows: rows,
            sentinel: ["id": .text("zz-sentinel"), "name": .text("sentinel")]
        )
        #expect(indexed.removed == 1)
        expectSameOutcome(indexed, scanned)
    }

    /// A UUID operand compares with the uppercase text, so lowercase UUID text
    /// is a different key and is not deleted.
    @Test func lowercaseUUIDTextIsNotMatchedByUUIDOperand() async throws {
        let target = letteredUUID(0x04)
        let lowered = target.uuidString.lowercased()
        #expect(lowered != target.uuidString, "the lowercase spelling must differ, or this test is vacuous")
        let rows: [[String: TypedValue]] = [
            ["id": .text(lowered), "name": .text("a")],
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            .eq(Column(table: "labels", name: "id"), .uuid(target)),
            table: labelsTable(),
            rows: rows,
            sentinel: ["id": .text("zz-sentinel"), "name": .text("sentinel")]
        )
        #expect(indexed.removed == 0)
        #expect(indexed.remainingCount == 1)
        expectSameOutcome(indexed, scanned)
    }

    /// INTEGER primary key: the delete names one of five rows.
    @Test func intKeyEqualityMatchesTheScan() async throws {
        let rows: [[String: TypedValue]] = (1...5).map { ["id": .int(Int64($0)), "v": .int(Int64($0) * 10)] }
        let (indexed, scanned) = try await indexedAndScanned(
            .eq(Column(table: "nums", name: "id"), .int(3)),
            table: numsTable(),
            rows: rows,
            sentinel: ["id": .int(100), "v": .int(0)]
        )
        #expect(indexed.removed == 1)
        expectSameOutcome(indexed, scanned)
    }

    /// An `in` list holding `.null` and a text member deletes only the row the
    /// text member names, as the scan does. Under three-valued NULL logic
    /// (S-233) the NULL member makes `in` UNKNOWN on a non-matching row, and a
    /// NULL key is UNKNOWN for every member, so the NULL-keyed row stays.
    @Test func inListWithNullAndTextMatchesTheScan() async throws {
        let rows: [[String: TypedValue]] = [
            kvRow("k0", 0), kvRow("k1", 1), kvRow("k2", 2),
            ["id": .null, "v": .int(9)],
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            .in(Column(table: "kv", name: "id"), [.null, .text("k1")]),
            table: nullableKVTable(),
            rows: rows,
            sentinel: kvSentinel()
        )
        #expect(indexed.removed == 1, "only the row with id k1; the NULL-keyed row is UNKNOWN")
        #expect(indexed.remainingCount == 3)
        expectSameOutcome(indexed, scanned)
    }

    /// Equality to `.null` is UNKNOWN on every row (S-233), the NULL-keyed row
    /// included, so the delete removes nothing and agrees with the scan.
    @Test func equalityToNullMatchesTheScan() async throws {
        let rows: [[String: TypedValue]] = [
            kvRow("k0", 0), kvRow("k1", 1), kvRow("k2", 2),
            ["id": .null, "v": .int(9)],
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            idEquals("kv", .null),
            table: nullableKVTable(),
            rows: rows,
            sentinel: kvSentinel()
        )
        #expect(indexed.removed == 0, "equality to NULL matches no row")
        #expect(indexed.remainingCount == 4)
        expectSameOutcome(indexed, scanned)
    }

    /// An `in` list with no members deletes nothing.
    @Test func inListWithNoValuesMatchesTheScan() async throws {
        let rows = (0..<3).map { kvRow("k\($0)", Int64($0)) }
        let (indexed, scanned) = try await indexedAndScanned(
            .in(Column(table: "kv", name: "id"), []),
            table: kvTable(),
            rows: rows,
            sentinel: kvSentinel()
        )
        #expect(indexed.removed == 0)
        #expect(indexed.remainingCount == 3)
        expectSameOutcome(indexed, scanned)
    }

    /// A keyless table announces a delete only for rows that carry a row_id.
    /// Rows without one are deleted and counted, and produce no notification.
    @Test func keylessTableMatchesTheScan() async throws {
        var rows: [[String: TypedValue]] = []
        for index in 0..<3 {
            rows.append(["row_id": .uuid(letteredUUID(UInt8(0x10 + index))), "label": .text("x")])
        }
        rows.append(["label": .text("x")])
        rows.append(["label": .text("x")])
        rows.append(["row_id": .uuid(letteredUUID(0x13)), "label": .text("y")])

        let (indexed, scanned) = try await indexedAndScanned(
            .eq(Column(table: "events", name: "label"), .text("x")),
            table: TableDeclaration(name: "events", columns: [.uuid("row_id"), .text("label")], primaryKey: []),
            rows: rows,
            sentinel: ["row_id": .uuid(letteredUUID(0x20)), "label": .text("sentinel")]
        )
        #expect(indexed.removed == 5)
        #expect(indexed.noticeCount == 3, "the three rows with a row_id announce; the two without do not")
        expectSameOutcome(indexed, scanned)
    }

    /// Two rows with the same composite key are two rows, and a delete naming
    /// that key deletes both. InMemory does not enforce composite primary-key
    /// uniqueness: every composite-key row gets its own storage slot.
    @Test func compositeKeyDuplicatesAreBothDeletedLikeTheScan() async throws {
        let rows: [[String: TypedValue]] = [
            iixRow("t0", "i0", v: 1),
            iixRow("t0", "i0", v: 2),
            iixRow("t0", "i1", v: 3),
            iixRow("t1", "i0", v: 4),
        ]
        let (indexed, scanned) = try await indexedAndScanned(
            .and([
                .eq(Column(table: "iix", name: "term"), .text("t0")),
                .eq(Column(table: "iix", name: "item_id"), .text("i0")),
            ]),
            table: iixTable(),
            rows: rows,
            sentinel: iixRow("sentinel", "sentinel")
        )
        #expect(indexed.removed == 2)
        #expect(indexed.remainingCount == 2)
        expectSameOutcome(indexed, scanned)
    }

    /// One delete that names several keys deletes each row it names, and only
    /// those; a listed value with no row deletes nothing.
    @Test func multiRowInDeleteMatchesTheScan() async throws {
        let rows = (0..<8).map { kvRow("k\($0)", Int64($0)) }
        let (indexed, scanned) = try await indexedAndScanned(
            .in(Column(table: "kv", name: "id"), [.text("k1"), .text("k3"), .text("k5"), .text("k9")]),
            table: kvTable(),
            rows: rows,
            sentinel: kvSentinel()
        )
        #expect(indexed.removed == 3)
        #expect(indexed.noticeCount == 3)
        #expect(indexed.remainingCount == 5)
        expectSameOutcome(indexed, scanned)
    }
}

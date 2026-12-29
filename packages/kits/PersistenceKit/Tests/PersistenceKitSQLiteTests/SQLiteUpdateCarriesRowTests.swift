// SQLiteUpdateCarriesRowTests.swift
//
// SQLite `update(where:)` carries the statement's post-update row
// (PERSISTENCEKIT_SPEC B-20, S-245, S-298 Q1) and keys its changes by the
// delete rule (B-11, K-481).
//
// - A change is emitted when its selected key decodes. When pairing and
//   decoding succeed, `values` is the `RETURNING *` row, decoded as the read
//   path decodes it, and equals `query` on a plaintext table.
// - `values` is nil when pairing or decoding cannot establish the row (for
//   example, a written cell the strict decoder refuses, or a rowid-alias write).
// - A TEXT primary key emits under the delete-rule key, which equals the insert
//   and delete keys of the row.
// - No match, a failed write and a rolled-back transaction record no change.
//
// Each case subscribes before its writes and ends with a marker insert on the
// same table. The changes delivered before the marker's insert are the case's
// whole output, so a case that expects no change needs no absence window.
// Rust twins: `rust/tests/update_carries_row_tests/` (R-14).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite(.timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct SQLiteUpdateCarriesRowTests {

    // MARK: - Carries the post-update row

    @Test func sqliteUpdateCarriesPostUpdateRowPerRow() async throws {
        let storage = try await makeStorage()
        let keys = (0..<3).map { _ in UUID() }
        for (i, key) in keys.enumerated() {
            try await insertItem(storage, key, body: "body-\(i)", n: Int64(i * 10), tag: "a")
        }
        var updated = 0
        let seen = try await changes(on: storage, table: "items") {
            updated = try await storage.rowStore.update(
                table: "items", values: ["tag": .text("b")], where: tagIs("items", "a"))
        }
        #expect(updated == 3)
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 3, "one change per matched row, got \(updates.count)")
        #expect(Set(updates.compactMap(\.rowKey)) == Set(keys), "each change carries its row's key")
        try await expectEachChangeCarriesItsRow(updates, storage, table: "items")
        await storage.close()
    }

    @Test func sqliteUpdateMatchingNoRowEmitsNoChange() async throws {
        let storage = try await makeStorage()
        try await insertItem(storage, UUID(), body: "x", n: 1, tag: "a")
        var updated = -1
        let seen = try await changes(on: storage, table: "items") {
            updated = try await storage.rowStore.update(
                table: "items", values: ["tag": .text("b")], where: tagIs("items", "none"))
        }
        #expect(updated == 0)
        #expect(seen.isEmpty, "an update matching no row records no change; got \(seen.map(\.event))")
        await storage.close()
    }

    @Test func sqliteFailedUpdateEmitsNoChange() async throws {
        let storage = try await makeStorage()
        let first = UUID(), second = UUID()
        try await insertItem(storage, first, body: "one", n: 1, tag: "a")
        try await insertItem(storage, second, body: "two", n: 2, tag: "b")
        let seen = try await changes(on: storage, table: "items") {
            // Rewriting the first row's key to the second's violates the PRIMARY KEY.
            await #expect(throws: (any Error).self) {
                try await storage.rowStore.update(
                    table: "items", values: ["row_id": .uuid(second)], where: rowIDIs("items", first))
            }
        }
        #expect(seen.isEmpty, "a failed update records no change; got \(seen.map(\.event))")
        #expect(try await stored(storage, "items", rowIDIs("items", first)).count == 1, "the failed write left the row")
        await storage.close()
    }

    @Test func sqliteRolledBackUpdateEmitsNoChange() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await insertItem(storage, key, body: "x", n: 1, tag: "a")
        let predicate = rowIDIs("items", key)
        let seen = try await changes(on: storage, table: "items") {
            await #expect(throws: UpdateCarriesRowRolledBack.self) {
                try await storage.transaction { txn in
                    _ = try await txn.rowStore.update(table: "items", values: ["tag": .text("b")], where: predicate)
                    throw UpdateCarriesRowRolledBack()
                }
            }
        }
        #expect(seen.isEmpty, "a rolled-back update records no change; got \(seen.map(\.event))")
        await storage.close()
    }

    @Test func sqliteCommittedTransactionUpdateCarriesRow() async throws {
        let storage = try await makeStorage()
        let keys = [UUID(), UUID()]
        for (i, key) in keys.enumerated() {
            try await insertItem(storage, key, body: "body-\(i)", n: Int64(i), tag: "a")
        }
        let predicate = tagIs("items", "a")
        let seen = try await changes(on: storage, table: "items") {
            let updated = try await storage.transaction { txn in
                try await txn.rowStore.update(table: "items", values: ["n": .int(99)], where: predicate)
            }
            #expect(updated == 2)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 2, "the committed transaction delivers one change per row, got \(updates.count)")
        #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
        try await expectEachChangeCarriesItsRow(updates, storage, table: "items")
        await storage.close()
    }

    @Test func sqliteUpdateRewritingPrimaryKeyCarriesPostUpdateRowAndKey() async throws {
        let storage = try await makeStorage()
        let old = UUID(), new = UUID()
        try await insertItem(storage, old, body: "kept", n: 7, tag: "a")
        let seen = try await changes(on: storage, table: "items") {
            let updated = try await storage.rowStore.update(
                table: "items", values: ["row_id": .uuid(new), "tag": .text("b")], where: rowIDIs("items", old))
            #expect(updated == 1)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.map(\.rowKey) == [Optional(new)], "the change carries the post-update key")
        let row = try await stored(storage, "items", rowIDIs("items", new))
        #expect(row.count == 1)
        #expect(updates.first?.values == row.first,
                "the change must carry the post-update row \(String(describing: row.first)); carried \(String(describing: updates.first?.values))")
        await storage.close()
    }

    @Test func sqliteUpdateKeepsChangedColumnsWhileCarryingRow() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await insertItem(storage, key, body: "same", n: 1, tag: "a")
        let seen = try await changes(on: storage, table: "items") {
            _ = try await storage.rowStore.update(
                table: "items", values: ["body": .text("same"), "n": .int(2)], where: rowIDIs("items", key))
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 1)
        #expect(updates.first?.changedColumns == ["n"],
                "a SET column equal to its stored value stays out of changedColumns; got \(String(describing: updates.first?.changedColumns))")
        try await expectEachChangeCarriesItsRow(updates, storage, table: "items")
        await storage.close()
    }

    // MARK: - TEXT primary key (K-481)

    @Test func sqliteTextPrimaryKeyUpdateEmitsUnderDeleteKey() async throws {
        let storage = try await makeStorage()
        let ids = ["fact-not-a-uuid", "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D"]
        var postUpdate: [String: [[String: TypedValue]]] = [:]
        let seen = try await changes(on: storage, table: "facts") {
            for id in ids {
                _ = try await storage.rowStore.insert(table: "facts", values: ["id": .text(id), "body": .text("before")])
                _ = try await storage.rowStore.update(table: "facts", values: ["body": .text("after")], where: factIDIs(id))
                postUpdate[id] = try await stored(storage, "facts", factIDIs(id))
                _ = try await storage.rowStore.delete(table: "facts", where: factIDIs(id))
            }
        }
        for (index, id) in ids.enumerated() {
            let ofRow = Array(seen.dropFirst(index * 3).prefix(3))
            #expect(ofRow.map(\.event) == [.insert, .update, .delete],
                    "\(id): insert, update and delete each record one change; got \(ofRow.map(\.event))")
            guard ofRow.count == 3 else { continue }
            let insertKey = try #require(ofRow[0].rowKey)
            #expect(ofRow[1].rowKey == insertKey, "\(id): the update key must be the insert key")
            #expect(ofRow[2].rowKey == insertKey, "\(id): the delete key must be the insert key")
            #expect(ofRow[1].values == postUpdate[id]?.first,
                    "\(id): the update carries the post-update row; carried \(String(describing: ofRow[1].values))")
        }
        await storage.close()
    }

    @Test func sqliteTextPrimaryKeyRewriteEmitsUnderDeleteKey() async throws {
        let storage = try await makeStorage()
        _ = try await storage.rowStore.insert(table: "facts", values: ["id": .text("fact-old"), "body": .text("b")])
        var postUpdate: [[String: TypedValue]] = []
        let seen = try await changes(on: storage, table: "facts") {
            let updated = try await storage.rowStore.update(
                table: "facts", values: ["id": .text("fact-new")], where: factIDIs("fact-old"))
            #expect(updated == 1)
            postUpdate = try await stored(storage, "facts", factIDIs("fact-new"))
            _ = try await storage.rowStore.delete(table: "facts", where: factIDIs("fact-new"))
        }
        #expect(seen.map(\.event) == [.update, .delete], "the rewrite and the delete each record one change; got \(seen.map(\.event))")
        let newKey = RowKeyDerivation.deterministicRowKey(from: "fact-new")
        #expect(seen.map(\.rowKey) == [Optional(newKey), Optional(newKey)],
                "the rewrite emits under the post-update key, the key the delete of that row announces")
        #expect(postUpdate.count == 1)
        #expect(seen.first(where: { $0.event == .update })?.values == postUpdate.first,
                "the rewrite carries the post-update row")
        await storage.close()
    }
}

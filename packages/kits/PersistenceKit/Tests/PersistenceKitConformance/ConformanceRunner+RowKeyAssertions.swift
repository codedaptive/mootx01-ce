// ConformanceRunner+RowKeyAssertions.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// One INSERT, one UPDATE and one DELETE on `table`. Each touches the one row whose
    /// `name` is "a", and the insert writes `rowID` as the `row_id`. Every change must carry
    /// `expected` as its key, and the insert's RowHandle must carry it too.
    func assertRowIDLifecycle(
        _ storage: any Storage,
        table: String,
        rowID: TypedValue,
        expected: RowKey,
        path: RowKeyFixturePath
    ) async {
        // Subscribed before the statements, so no change they produce is missed.
        let (mailbox, reader) = collectChanges(
            storage.observer.observe(table: table, events: [.insert, .update, .delete]))
        let byName = StoragePredicate.eq(Column(table: table, name: "name"), .text("a"))
        do {
            let (handleKey, updated, deleted) = try await withRowStore(storage, path) { rows in
                let handle = try await rows.insert(table: table, values: [
                    "row_id": rowID, "name": .text("a"), "v": .text("1"),
                ])
                let affected = try await rows.update(table: table, values: ["v": .text("9")], where: byName)
                let removed = try await rows.delete(table: table, where: byName)
                return (handle.key, affected, removed)
            }
            #expect(handleKey == expected,
                    "\(backendName): insert into \(table) must return RowHandle key \(expected), got \(handleKey)")
            #expect(updated == 1, "\(backendName): UPDATE on \(table) must report one affected row, got \(updated)")
            #expect(deleted == 1, "\(backendName): DELETE on \(table) must report one affected row, got \(deleted)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.insert, .update, .delete],
                "\(backendName): \(table) must record insert, update and delete in order, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [expected, expected, expected]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): every change on \(table) must be keyed by the row_id, got \(changes.map(\.rowKey))")
    }

    /// Two UPSERTs of one `row_id` on `table`, which has a unique index on that column: a miss,
    /// then a hit that changes `v`. Both changes must carry `expected`, and one row must remain
    /// with the hit's `v`. The event kind is not checked, because a backend may report a miss as
    /// an insert or as an update.
    func assertUpsertKeysFromRowID(
        _ storage: any Storage, table: String, expected: RowKey, path: RowKeyFixturePath
    ) async {
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.insert, .update]))
        do {
            let keys = try await withRowStore(storage, path) { rows in
                let miss = try await rows.upsert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("a"), "v": .text("1"),
                ], conflictColumns: ["row_id"])
                let hit = try await rows.upsert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("a"), "v": .text("2"),
                ], conflictColumns: ["row_id"])
                return [miss.key, hit.key]
            }
            #expect(keys == [expected, expected],
                    "\(backendName): both upserts on \(table) must return the row_id as key, got \(keys)")
        } catch {
            Issue.record("\(backendName): upsert on \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        let expectedKeys: [RowKey?] = [expected, expected]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): both upserts on \(table) must be keyed by the row_id, got \(changes.map(\.rowKey))")
        do {
            let remaining = try await storage.rowStore.count(table: table, where: nil)
            #expect(remaining == 1, "\(backendName): the hit must update the one row of \(table), got \(remaining)")
            let hit = try await storage.rowStore.count(
                table: table, where: .eq(Column(table: table, name: "v"), .text("2")))
            #expect(hit == 1, "\(backendName): the stored row of \(table) must carry v = 2, matched \(hit)")
        } catch {
            Issue.record("\(backendName): count on \(table): \(error)")
        }
    }
}

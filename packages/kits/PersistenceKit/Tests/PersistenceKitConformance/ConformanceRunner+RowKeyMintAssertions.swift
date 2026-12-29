// ConformanceRunner+RowKeyMintAssertions.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// One INSERT with `rowID` as the `row_id`, then an UPDATE and a DELETE of the row.
    /// The UPDATE and DELETE must each count one row. Every backend records the insert only,
    /// keyed by the minted key: a row whose `row_id` does not decode has no key to deliver on
    /// UPDATE or DELETE. The subscription still covers all three events, so a surplus change
    /// fails the event check.
    func assertUndecodableRowIDMintsKey(
        _ storage: any Storage, table: String, rowID: TypedValue, path: RowKeyFixturePath
    ) async {
        let (mailbox, reader) = collectChanges(
            storage.observer.observe(table: table, events: [.insert, .update, .delete]))
        let byName = StoragePredicate.eq(Column(table: table, name: "name"), .text("a"))
        var minted: RowKey?
        do {
            let (key, updated, deleted) = try await withRowStore(storage, path) { rows in
                let handle = try await rows.insert(table: table, values: [
                    "row_id": rowID, "name": .text("a"), "v": .text("1"),
                ])
                let affected = try await rows.update(table: table, values: ["v": .text("9")], where: byName)
                let removed = try await rows.delete(table: table, where: byName)
                return (handle.key, affected, removed)
            }
            minted = key
            #expect(updated == 1, "\(backendName): UPDATE on \(table) must count one row, got \(updated)")
            #expect(deleted == 1, "\(backendName): DELETE on \(table) must count one row, got \(deleted)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        guard let minted else { return }
        #expect(changes.map(\.event) == [.insert],
                "\(backendName): \(table) must record the insert only, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [minted]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): changes on \(table) must carry the minted key \(minted), got \(changes.map(\.rowKey))")
    }

    /// Unsupported undeclared tables reject the insert with invalidQuery and
    /// deliver no change, whether the written values include a row_id or not.
    func assertUndeclaredInsertRefused(
        _ storage: any Storage, table: String, rowID: TypedValue?, path: RowKeyFixturePath
    ) async {
        let (mailbox, reader) = collectChanges(
            storage.observer.observe(table: table, events: [.insert, .update, .delete]))
        defer { reader.cancel() }
        let values = ["name": TypedValue.text("a"), "v": .text("1")]
            .merging(rowID.map { ["row_id": $0] } ?? [:]) { _, written in written }
        do {
            _ = try await withRowStore(storage, path) { rows in
                try await rows.insert(table: table, values: values)
            }
            Issue.record("\(backendName): insert into undeclared \(table) must throw invalidQuery")
        } catch let error as StorageError {
            if case .invalidQuery = error {} else {
                Issue.record("\(backendName): insert into undeclared \(table) must throw invalidQuery, got \(error)")
            }
        } catch {
            Issue.record("\(backendName): insert into undeclared \(table) must throw StorageError.invalidQuery, got \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        #expect(changes.isEmpty, "\(backendName): refused insert into \(table) must deliver no change")
    }

    /// One INSERT into `table` with no `row_id`. Exactly one change must arrive: the insert,
    /// keyed by the key the RowHandle returns.
    func assertMintedInsertKey(
        _ storage: any Storage, table: String, path: RowKeyFixturePath
    ) async {
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.insert]))
        var minted: RowKey?
        do {
            let handle = try await withRowStore(storage, path) { rows in
                try await rows.insert(table: table, values: ["name": .text("a"), "v": .text("1")])
            }
            minted = handle.key
        } catch {
            Issue.record("\(backendName): insert into \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        guard let minted else { return }
        #expect(changes.map(\.event) == [.insert],
                "\(backendName): \(table) must record one insert, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [minted]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the insert on \(table) must carry the RowHandle key \(minted), got \(changes.map(\.rowKey))")
    }

    /// One INSERT of a row named a whose `keyColumn` holds `before`, then an UPDATE of that row
    /// that sets `keyColumn` to `after`. The UPDATE must count one row and record one change,
    /// keyed by `after`. The subscription covers updates only, so the insert's change is not
    /// counted.
    func assertUpdateAnnouncesPostUpdateKey(
        _ storage: any Storage,
        table: String,
        keyColumn: String,
        before: UUID,
        after: UUID,
        path: RowKeyFixturePath
    ) async {
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        let byName = StoragePredicate.eq(Column(table: table, name: "name"), .text("a"))
        do {
            let updated = try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    keyColumn: .uuid(before), "name": .text("a"), "v": .text("1"),
                ])
                return try await rows.update(table: table, values: [keyColumn: .uuid(after)], where: byName)
            }
            #expect(updated == 1, "\(backendName): UPDATE on \(table) must count one row, got \(updated)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.update],
                "\(backendName): \(table) must record one update, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [after]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the UPDATE on \(table) must announce the post-update key \(after), got \(changes.map(\.rowKey))")
    }
}

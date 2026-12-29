// ConformanceRunner+RowKeyUpdates.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// An UPDATE that rewrites the key column announces the post-update key (B-11, K-591).
    /// Two declared shapes, one row named a in each: a single-column `.uuid` primary key `id`
    /// set from A to B, and a table with no key whose `row_id` is set from A to B. Each UPDATE
    /// must announce B. A backend that keys an UPDATE from the row as it was before (the K-591
    /// divergence) announces A and fails.
    public func updateCarriesPostUpdateKey(path: RowKeyFixturePath = .pooled) async throws {
        let before = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let after = try #require(UUID(uuidString: rowKeyFixtureOtherRowID))
        let keyedName = "rk_post_pk"
        let keylessName = "rk_post_row"
        let storage = try await openRowKeyStorage(declared: [
            TableDeclaration(
                name: keyedName, columns: [.uuid("id"), .text("name"), .text("v")], primaryKey: ["id"]),
            TableDeclaration(
                name: keylessName, columns: [.uuid("row_id"), .text("name"), .text("v")], primaryKey: []),
        ], undeclaredCreates: [])
        defer { Task { await storage.close() } }
        await assertUpdateAnnouncesPostUpdateKey(
            storage, table: keyedName, keyColumn: "id", before: before, after: after, path: path)
        await assertUpdateAnnouncesPostUpdateKey(
            storage, table: keylessName, keyColumn: "row_id", before: before, after: after, path: path)
    }

    /// A composite declared key takes its change key from its first column when that column
    /// holds a Uuid value (B-11). The key is (`id`, `part`), with `id` a `.uuid`, so the insert
    /// must announce `id` as its change key and return it as the RowHandle key. A composite key
    /// that mints a fresh key instead (the K-590 divergence) fails here.
    public func compositeKeyKeysFromFirstColumn(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let table = "rk_composite"
        let storage = try await openRowKeyStorage(declared: [
            TableDeclaration(
                name: table, columns: [.uuid("id"), .text("part"), .text("name"), .text("v")],
                primaryKey: ["id", "part"]),
        ], undeclaredCreates: [])
        defer { Task { await storage.close() } }
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.insert]))
        do {
            let handle = try await withRowStore(storage, path) { rows in
                try await rows.insert(table: table, values: [
                    "id": .uuid(key), "part": .text("p"), "name": .text("a"), "v": .text("1"),
                ])
            }
            #expect(handle.key == key,
                    "\(backendName): insert into \(table) must return its first column \(key) as RowHandle key, got \(handle.key)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.insert],
                "\(backendName): \(table) must record one insert, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [key]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the insert on \(table) must be keyed by its first column \(key), got \(changes.map(\.rowKey))")
    }

    /// An UPDATE and a DELETE on a table with no key, whose `row_id` holds text that does not
    /// decode, record no change and still count the row (B-11 case 3, S-45). The row was
    /// inserted under a minted key, and the observer must not announce that key for either
    /// statement. A backend that keeps the minted key for them (the K-557 divergence) fails here.
    public func noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange(path: RowKeyFixturePath = .pooled) async throws {
        let table = "rk_undec_ud"
        let storage = try await openRowKeyStorage(declared: [
            TableDeclaration(name: table, columns: [.text("row_id"), .text("name"), .text("v")], primaryKey: []),
        ], undeclaredCreates: [])
        defer { Task { await storage.close() } }
        // The subscription covers updates and deletes only, so the insert's own change is not counted.
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update, .delete]))
        let byName = StoragePredicate.eq(Column(table: table, name: "name"), .text("a"))
        do {
            let (updated, deleted) = try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    "row_id": .text("not-a-uuid"), "name": .text("a"), "v": .text("1"),
                ])
                let affected = try await rows.update(table: table, values: ["v": .text("9")], where: byName)
                let removed = try await rows.delete(table: table, where: byName)
                return (affected, removed)
            }
            #expect(updated == 1, "\(backendName): UPDATE on \(table) must count one row, got \(updated)")
            #expect(deleted == 1, "\(backendName): DELETE on \(table) must count one row, got \(deleted)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.isEmpty,
                "\(backendName): UPDATE and DELETE on \(table) must record no change, got \(changes.map(\.event))")
    }
}

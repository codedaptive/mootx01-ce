// SQLiteUpdateCarriesRowTests+GeneratedAndNilValues.swift
// SQLiteUpdateCarriesRowTests: generated and keyless rows, and values nil when the pairing is not certain.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteUpdateCarriesRowTests {

    // MARK: - Generated and keyless rows

    @Test func sqliteUpdateCarriesPostUpdateGeneratedColumn() async throws {
        let storage = try await makeStorage()
        let keys = (0..<3).map { _ in UUID() }
        for (i, key) in keys.enumerated() {
            _ = try await storage.rowStore.insert(table: "flagged", values: [
                "row_id": .uuid(key), "flags": .bitmap(Int64(i)), "body": .text("body-\(i)"), "tag": .text("a"),
            ])
        }
        let seen = try await changes(on: storage, table: "flagged") {
            let updated = try await storage.rowStore.update(
                table: "flagged", values: ["flags": .bitmap(0x23)], where: tagIs("flagged", "a"))
            #expect(updated == 3)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 3)
        #expect(updates.allSatisfy { $0.values?["low"] == .int(3) },
                "each change carries the post-update generated value; got \(updates.map { String(describing: $0.values?["low"]) })")
        try await expectEachChangeCarriesItsRow(updates, storage, table: "flagged")
        await storage.close()
    }

    @Test func sqliteKeylessRowIdUpdateCarriesFullRow() async throws {
        let storage = try await makeStorage()
        let keys = [UUID(), UUID()]
        for (i, key) in keys.enumerated() {
            _ = try await storage.rowStore.insert(
                table: "keyless", values: ["row_id": .uuid(key), "body": .text("body-\(i)"), "tag": .text("a")])
        }
        let seen = try await changes(on: storage, table: "keyless") {
            let updated = try await storage.rowStore.update(
                table: "keyless", values: ["tag": .text("b")], where: tagIs("keyless", "a"))
            #expect(updated == 2)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 2)
        #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
        try await expectEachChangeCarriesItsRow(updates, storage, table: "keyless")
        await storage.close()
    }

    @Test func sqliteSharedRowIdRowsCarryTheSamePostUpdateRow() async throws {
        let storage = try await makeStorage()
        let shared = UUID()
        for _ in 0..<2 {
            _ = try await storage.rowStore.insert(
                table: "keyless", values: ["row_id": .uuid(shared), "body": .text("twin"), "tag": .text("a")])
        }
        let seen = try await changes(on: storage, table: "keyless") {
            let updated = try await storage.rowStore.update(
                table: "keyless", values: ["tag": .text("b")], where: tagIs("keyless", "a"))
            #expect(updated == 2)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.map(\.rowKey) == [Optional(shared), Optional(shared)], "two rows sharing row_id record two changes")
        let rows = try await stored(storage, "keyless", rowIDIs("keyless", shared))
        #expect(rows.count == 2)
        #expect(updates.allSatisfy { $0.values != nil && $0.values == rows.first },
                "both changes carry the one post-update row \(String(describing: rows.first)); carried \(updates.map { String(describing: $0.values) })")
        await storage.close()
    }

    @Test func sqliteDifferentlyCasedSetNameCarriesRow() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await insertItem(storage, key, body: "old", n: 1, tag: "a")
        let seen = try await changes(on: storage, table: "items") {
            let updated = try await storage.rowStore.update(
                table: "items", values: ["BODY": .text("new")], where: rowIDIs("items", key))
            #expect(updated == 1)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.map(\.rowKey) == [Optional(key)])
        #expect(updates.first?.values?["body"] == .text("new"), "SET \"BODY\" wrote physical body")
        try await expectEachChangeCarriesItsRow(updates, storage, table: "items")
        await storage.close()
    }

    // MARK: - values nil when the pairing is not certain

    @Test func sqliteUndecodableWrittenValueCarriesNilValues() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        _ = try await storage.rowStore.insert(
            table: "refs", values: ["row_id": .uuid(key), "ref": .uuid(UUID()), "tag": .text("a")])
        var updated = 0
        let seen = try await changes(on: storage, table: "refs") {
            updated = try await storage.rowStore.update(
                table: "refs", values: ["ref": .text("not-a-uuid")], where: rowIDIs("refs", key))
        }
        #expect(updated == 1, "the write applies and reports its count")
        let updates = seen.filter { $0.event == .update }
        #expect(updates.map(\.rowKey) == [Optional(key)], "one change under the row's key")
        #expect(updates.first?.changedColumns == ["ref"])
        #expect(updates.allSatisfy { $0.values == nil }, "a returned row the strict decoder refuses carries values nil")
        await storage.close()
    }

    @Test func sqliteRowidAliasWriteCarriesNilValues() async throws {
        let rowID = "11111111-1111-4111-8111-111111111111"
        let storage = try await makeStorage(SchemaDeclaration(
            kitID: "SQLiteUpdateCarriesRowAlias", version: 1, tables: []))
        try await storage.executeFixtureSQL([
            "CREATE TABLE t (id INTEGER PRIMARY KEY, row_id TEXT, v TEXT)",
            "INSERT INTO t (id, row_id, v) VALUES (1, '\(rowID)', 'v1')"
        ])
        let byV = StoragePredicate.eq(Column(table: "t", name: "v"), .text("v1"))
        let seen = try await changes(on: storage, table: "t") {
            let updated = try await storage.rowStore.update(table: "t", values: ["rowid": .int(9)], where: byV)
            #expect(updated == 1)
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.map(\.rowKey) == [UUID(uuidString: rowID)], "one change keyed by row_id")
        #expect(updates.allSatisfy { $0.values == nil },
                "a rowid-alias write moves the INTEGER PRIMARY KEY outside the SET names, so values is nil")
        #expect(try await stored(storage, "t", byV).first?["id"] == .int(9), "SET rowid rewrote the alias column")
        await storage.close()
    }

    /// S-298 puts triggers that suppress or rewrite rows of an observed table
    /// outside the observer contract. This case pins only port agreement: both
    /// ports announce every pre-read row with values nil, as they did before
    /// RETURNING, when a trigger suppresses the write.
    @Test func sqliteUpdateSuppressedByTriggerStillEmitsWithNilValues() async throws {
        let storage = try await makeStorage()
        try await storage.executeFixtureSQL([
            "CREATE TRIGGER items_suppress_update BEFORE UPDATE ON items BEGIN SELECT RAISE(IGNORE); END"
        ])
        let keys = [UUID(), UUID()]
        for (i, key) in keys.enumerated() {
            try await insertItem(storage, key, body: "body-\(i)", n: Int64(i), tag: "a")
        }
        let seen = try await changes(on: storage, table: "items") {
            let updated = try await storage.rowStore.update(
                table: "items", values: ["body": .text("suppressed")], where: tagIs("items", "a"))
            #expect(updated == 0, "the trigger suppresses both rows, so no row changes")
        }
        let updates = seen.filter { $0.event == .update }
        #expect(updates.count == 2, "every pre-read row is announced, got \(updates.count)")
        #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
        #expect(updates.allSatisfy { $0.values == nil }, "a suppressed row has no returned row, so values is nil")
        #expect(updates.allSatisfy { $0.changedColumns == ["body"] })
        await storage.close()
    }
}

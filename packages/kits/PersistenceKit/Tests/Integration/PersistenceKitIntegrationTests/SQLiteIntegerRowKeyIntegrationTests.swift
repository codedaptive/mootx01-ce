import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("SQLite integer primary key row keys", .persistenceScratchDirectory)
struct SQLiteIntegerRowKeyIntegrationTests {
    @Test(arguments: [
        (Int64(0), "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
        (Int64(1), "24645161-17d4-5be8-bc7b-3721c9a75bc5"),
        (Int64(-1), "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        (Int64(42), "052187c2-1ba7-5b50-95dd-f38323c2229a"),
        (Int64.min, "4a919fb4-3264-59f9-b57d-5c9439bb7213"),
        (Int64.max, "689af5fc-c45f-595b-965c-ae839ec6010d"),
    ])
    func integerPrimaryKeyIsStableAcrossChangesAndStores(_ vector: (Int64, String)) async throws {
        let (id, expectedText) = vector
        let expected = try #require(UUID(uuidString: expectedText))
        let schema = SchemaDeclaration(kitID: "IntegerRowKey", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.int("id"), .text("note")], primaryKey: ["id"]),
        ])
        let first = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(
                url: PersistenceScratchDirectory.url("first-\(expectedText).sqlite"), busyTimeout: 5.0)))
        let second = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(
                url: PersistenceScratchDirectory.url("second-\(expectedText).sqlite"), busyTimeout: 5.0)))
        try await first.open(schema: schema)
        try await second.open(schema: schema)

        let stream = first.observer.observe(table: "items", events: [.insert, .update, .delete])
        let handle = try await first.rowStore.insert(table: "items", values: ["id": .int(id), "note": .text("before")])
        let other = try await second.rowStore.insert(table: "items", values: ["id": .int(id), "note": .text("before")])
        let predicate = StoragePredicate.eq(Column(table: "items", name: "id"), .int(id))
        _ = try await first.rowStore.update(table: "items", values: ["note": .text("after")], where: predicate)
        _ = try await first.rowStore.delete(table: "items", where: predicate)
        // The marker bounds the observed changes even when update or delete emits none.
        _ = try await first.rowStore.insert(table: "items", values: ["id": .int(id), "note": .text("marker")])
        var changes: [TableChange] = []
        for await change in stream {
            if change.event == .insert, change.values?["note"] == .text("marker") { break }
            changes.append(change)
        }

        #expect(handle.key == expected, "\(id): insert handle")
        #expect(other.key == expected, "\(id): independent store insert handle")
        #expect(changes.map(\.event) == [.insert, .update, .delete], "\(id): one change per operation")
        for event in [StorageEvent.insert, .update, .delete] {
            #expect(changes.filter { $0.event == event }.map(\.rowKey) == [expected], "\(id): \(event) change key")
        }
        await first.close()
        await second.close()
    }
}

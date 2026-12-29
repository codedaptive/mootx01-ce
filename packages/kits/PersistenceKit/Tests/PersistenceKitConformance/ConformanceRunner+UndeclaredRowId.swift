// ConformanceRunner+UndeclaredRowId.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// Fixture (a): a dataset table created outside the opened schema, with a `row_id`
    /// TEXT column, a `name` TEXT column and no primary key. Its UPDATE and DELETE changes
    /// are keyed by `row_id`, which holds UUID text, so each change must carry its row's
    /// UUID. The table sits outside the schema, so the fixture runs only where
    /// `supportsUndeclaredTables` is true. Each statement's error is recorded on its own,
    /// so a failing statement does not hide the expectations after it.
    func undeclaredRowIdUpdateAndDeleteFixture() async throws {
        guard supportsUndeclaredTables else { return }
        let storage = try await factory()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ConformanceRowIdKit", version: 1, tables: []))
        defer { Task { await storage.close() } }

        let r1 = try #require(UUID(uuidString: "11111111-1111-4111-8111-111111111111"))
        let r2 = try #require(UUID(uuidString: "22222222-2222-4222-8222-222222222222"))
        let r3 = try #require(UUID(uuidString: "33333333-3333-4333-8333-333333333333"))
        let id = UUID()
        let table = datasetTableName(id)
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: [.text("row_id"), .text("name"), .text("v")]),
            indexes: [])
        try await storage.datasetStore.appendRows(id: id, rows: [
            ["row_id": .text("11111111-1111-4111-8111-111111111111"), "name": .text("a"), "v": .text("x")],
            ["row_id": .text("22222222-2222-4222-8222-222222222222"), "name": .text("a"), "v": .text("x")],
            ["row_id": .text("33333333-3333-4333-8333-333333333333"), "name": .text("b"), "v": .text("x")],
        ])
        let byA = StoragePredicate.eq(Column(table: table, name: "name"), .text("a"))
        let byB = StoragePredicate.eq(Column(table: table, name: "name"), .text("b"))

        // UPDATE where name = a: two rows, both keyed by row_id.
        let (updates, updateReader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            let updated = try await storage.rowStore.update(table: table, values: ["v": .text("z")], where: byA)
            #expect(updated == 2, "\(backendName): UPDATE on \(table) must report two affected rows, got \(updated)")
        } catch {
            Issue.record("\(backendName): UPDATE on \(table): \(error)")
        }
        let updateChanges = await awaitChanges(updates, storage: storage, table: table)
        updateReader.cancel()
        #expect(updateChanges.count == 2,
                "\(backendName): UPDATE on \(table) must record two changes, got \(updateChanges.count)")
        #expect(Set(updateChanges.compactMap(\.rowKey)) == [r1, r2],
                "\(backendName): UPDATE on \(table) must key its changes by row_id r1 and r2")

        // DELETE where name = b: one row, keyed by r3.
        let (deletesB, deleteBReader) = collectChanges(storage.observer.observe(table: table, events: [.delete]))
        do {
            let deleted = try await storage.rowStore.delete(table: table, where: byB)
            #expect(deleted == 1, "\(backendName): DELETE of name b on \(table) must report one affected row, got \(deleted)")
        } catch {
            Issue.record("\(backendName): DELETE of name b on \(table): \(error)")
        }
        let deleteBChanges = await awaitChanges(deletesB, storage: storage, table: table)
        deleteBReader.cancel()
        #expect(deleteBChanges.count == 1,
                "\(backendName): DELETE of name b on \(table) must record one change, got \(deleteBChanges.count)")
        #expect(Set(deleteBChanges.compactMap(\.rowKey)) == [r3],
                "\(backendName): DELETE of name b on \(table) must key its change by row_id r3")

        // DELETE where name = a: two rows, keyed by r1 and r2.
        let (deletesA, deleteAReader) = collectChanges(storage.observer.observe(table: table, events: [.delete]))
        do {
            let deleted = try await storage.rowStore.delete(table: table, where: byA)
            #expect(deleted == 2, "\(backendName): DELETE of name a on \(table) must report two affected rows, got \(deleted)")
        } catch {
            Issue.record("\(backendName): DELETE of name a on \(table): \(error)")
        }
        let deleteAChanges = await awaitChanges(deletesA, storage: storage, table: table)
        deleteAReader.cancel()
        #expect(deleteAChanges.count == 2,
                "\(backendName): DELETE of name a on \(table) must record two changes, got \(deleteAChanges.count)")
        #expect(Set(deleteAChanges.compactMap(\.rowKey)) == [r1, r2],
                "\(backendName): DELETE of name a on \(table) must key its changes by row_id r1 and r2")

        let remaining = try await storage.rowStore.count(table: table, where: nil)
        #expect(remaining == 0, "\(backendName): \(table) must be empty after both DELETEs, got \(remaining)")
    }
}

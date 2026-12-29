// ObserverUndeclaredRowIDFixtures.swift
//
// The undeclared row_id table seed and its pooled and transaction halves
// of PostgreSQLObserverTests (PostgreSQLObserverTests.swift).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLObserverTests {
    /// Seeds the undeclared dataset table for `id`, created outside the opened schema, with
    /// three rows whose row_id is UUID text: r1 and r2 are named "a", r3 is named "b".
    func seedUndeclaredRowIDTable(_ storage: PostgreSQLStorage, id: UUID) async throws {
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: [.text("row_id"), .text("name"), .text("v")]),
            indexes: [])
        try await storage.datasetStore.appendRows(id: id, rows: [
            ["row_id": .text("11111111-1111-4111-8111-111111111111"), "name": .text("a"), "v": .text("x")],
            ["row_id": .text("22222222-2222-4222-8222-222222222222"), "name": .text("a"), "v": .text("x")],
            ["row_id": .text("33333333-3333-4333-8333-333333333333"), "name": .text("b"), "v": .text("x")],
        ])
    }

    /// The pooled-store half of the undeclared row_id case. Each statement runs on its own
    /// subscription, taken before the statement, and is followed by an ordered marker
    /// that ends the statement's delivered changes.
    func pgUndeclaredRowIDPooled(_ storage: PostgreSQLStorage, r1: UUID, r2: UUID, r3: UUID) async throws {
        let id = UUID()
        let table = datasetTableName(id)
        try await seedUndeclaredRowIDTable(storage, id: id)

        let updates = storage.observer.observe(table: table, events: [.update])
        do {
            let updated = try await storage.rowStore.update(
                table: table, values: ["v": .text("z")], where: Self.byName(table, "a"))
            #expect(updated == 2, "pooled: UPDATE must report two affected rows, got \(updated)")
        } catch {
            Issue.record("pooled UPDATE: \(error)")
        }
        let updateChanges = await pgObserverAwait(updates, on: storage, table: table, event: .update)
        #expect(updateChanges.count == 2, "pooled: UPDATE must record two changes, got \(updateChanges.count)")
        #expect(Set(updateChanges.compactMap(\.rowKey)) == [r1, r2],
                "pooled: UPDATE must key its changes by row_id r1 and r2")

        let deletesB = storage.observer.observe(table: table, events: [.delete])
        do {
            let deleted = try await storage.rowStore.delete(table: table, where: Self.byName(table, "b"))
            #expect(deleted == 1, "pooled: DELETE of name b must report one affected row, got \(deleted)")
        } catch {
            Issue.record("pooled DELETE of name b: \(error)")
        }
        let deleteBChanges = await pgObserverAwait(deletesB, on: storage, table: table, event: .delete)
        #expect(deleteBChanges.count == 1,
                "pooled: DELETE of name b must record one change, got \(deleteBChanges.count)")
        #expect(Set(deleteBChanges.compactMap(\.rowKey)) == [r3],
                "pooled: DELETE of name b must key its change by row_id r3")

        let deletesA = storage.observer.observe(table: table, events: [.delete])
        do {
            let deleted = try await storage.rowStore.delete(table: table, where: Self.byName(table, "a"))
            #expect(deleted == 2, "pooled: DELETE of name a must report two affected rows, got \(deleted)")
        } catch {
            Issue.record("pooled DELETE of name a: \(error)")
        }
        let deleteAChanges = await pgObserverAwait(deletesA, on: storage, table: table, event: .delete)
        #expect(deleteAChanges.count == 2,
                "pooled: DELETE of name a must record two changes, got \(deleteAChanges.count)")
        #expect(Set(deleteAChanges.compactMap(\.rowKey)) == [r1, r2],
                "pooled: DELETE of name a must key its changes by row_id r1 and r2")

        let remaining = try await storage.rowStore.count(table: table, where: nil)
        #expect(remaining == 0, "pooled: the table must be empty after both DELETEs, got \(remaining)")
    }

    /// The transaction-block half of the undeclared row_id case. Both subscriptions are taken
    /// before the block. Nothing may arrive while the block runs; the changes arrive once it
    /// commits, in the order the statements ran.
    func pgUndeclaredRowIDTransaction(_ storage: PostgreSQLStorage, r1: UUID, r2: UUID, r3: UUID) async throws {
        let id = UUID()
        let table = datasetTableName(id)
        try await seedUndeclaredRowIDTable(storage, id: id)

        let updates = storage.observer.observe(table: table, events: [.update])
        let deletes = storage.observer.observe(table: table, events: [.delete])
        try await storage.transaction { txn in
            let updated = try await txn.rowStore.update(
                table: table, values: ["v": .text("z")], where: Self.byName(table, "a"))
            #expect(updated == 2, "transaction: UPDATE must report two affected rows, got \(updated)")
            let earlyUpdates = await pgObserverAwait(updates, on: storage, table: table, event: .update)
            #expect(earlyUpdates.isEmpty,
                    "transaction: an UPDATE change must arrive at commit; \(earlyUpdates.count) arrived inside the block")

            let deletedB = try await txn.rowStore.delete(table: table, where: Self.byName(table, "b"))
            #expect(deletedB == 1, "transaction: DELETE of name b must report one affected row, got \(deletedB)")
            let deletedA = try await txn.rowStore.delete(table: table, where: Self.byName(table, "a"))
            #expect(deletedA == 2, "transaction: DELETE of name a must report two affected rows, got \(deletedA)")
            let earlyDeletes = await pgObserverAwait(deletes, on: storage, table: table, event: .delete)
            #expect(earlyDeletes.isEmpty,
                    "transaction: a DELETE change must arrive at commit; \(earlyDeletes.count) arrived inside the block")
        }

        let committedUpdates = await pgObserverAwait(updates, on: storage, table: table, event: .update)
        #expect(committedUpdates.count == 2,
                "transaction: UPDATE must record two changes after commit, got \(committedUpdates.count)")
        #expect(Set(committedUpdates.compactMap(\.rowKey)) == [r1, r2],
                "transaction: UPDATE must key its changes by row_id r1 and r2")

        // Record order: the DELETE of name b first, then the two DELETEs of name a.
        let committedDeletes = await pgObserverAwait(deletes, on: storage, table: table, event: .delete)
        #expect(committedDeletes.count == 3,
                "transaction: the two DELETEs must record three changes after commit, got \(committedDeletes.count)")
        #expect(committedDeletes.first?.rowKey == r3,
                "transaction: the first change must be the DELETE of name b, keyed r3")
        #expect(Set(committedDeletes.dropFirst().compactMap(\.rowKey)) == [r1, r2],
                "transaction: the two DELETEs of name a must key their changes by r1 and r2")

        let remaining = try await storage.rowStore.count(table: table, where: nil)
        #expect(remaining == 0, "transaction: the table must be empty after both DELETEs, got \(remaining)")
    }
}

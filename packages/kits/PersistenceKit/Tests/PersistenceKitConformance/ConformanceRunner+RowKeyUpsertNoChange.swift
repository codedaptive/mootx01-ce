// ConformanceRunner+RowKeyUpsertNoChange.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// An UPSERT whose values hold only its conflict column changes nothing on a hit. The ON
    /// CONFLICT clause has no column to set, so it does nothing, and it must record no change
    /// (B-11). The row must stay as it was: one row, still holding v = 1.
    public func upsertThatChangesNothingRecordsNoChange(path: RowKeyFixturePath = .pooled) async throws {
        let table = "rk_up_nothing"
        let storage = try await openNameKeyedStorage(table: table)
        defer { Task { await storage.close() } }
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("n"), "v": .text("1"),
                ])
                _ = try await rows.upsert(table: table, values: ["name": .text("n")], conflictColumns: ["name"])
            }
            let remaining = try await storage.rowStore.count(table: table, where: nil)
            #expect(remaining == 1, "\(backendName): the upsert must leave one row in \(table), got \(remaining)")
            let unchanged = try await storage.rowStore.count(
                table: table, where: .eq(Column(table: table, name: "v"), .text("1")))
            #expect(unchanged == 1, "\(backendName): the upsert must leave v = 1 on \(table), matched \(unchanged)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.isEmpty,
                "\(backendName): an upsert that changes nothing on \(table) must record no change, got \(changes.map(\.event))")
    }

    /// A control. An UPSERT that hits the row and writes the values it already holds still goes
    /// through its DO UPDATE clause, so it records one update, keyed by the `row_id` it writes
    /// (B-11). Only the do-nothing case records no change, so this fixture must pass on every
    /// backend.
    public func upsertWithIdenticalValuesStillRecordsChange(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let table = "rk_up_identical"
        let storage = try await openNameKeyedStorage(table: table)
        defer { Task { await storage.close() } }
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            let handle = try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("n"), "v": .text("1"),
                ])
                return try await rows.upsert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("n"), "v": .text("1"),
                ], conflictColumns: ["name"])
            }
            #expect(handle.key == key,
                    "\(backendName): the identical upsert on \(table) must return the row_id \(key) as key, got \(handle.key)")
        } catch {
            Issue.record("\(backendName): upsert on \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.update],
                "\(backendName): the identical upsert on \(table) must record one update, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [key]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the identical upsert on \(table) must be keyed by the row_id \(key), got \(changes.map(\.rowKey))")
    }
}

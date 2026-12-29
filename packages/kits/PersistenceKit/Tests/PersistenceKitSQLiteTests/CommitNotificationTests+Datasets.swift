// CommitNotificationTests+Datasets.swift
// CommitNotificationTests: dataset row notifications (SQLite).

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension CommitNotificationTests {

    // MARK: - Dataset rows (SQLite)

    // `appendRows` reports one insert per row through the same commit buffer as a
    // row-store write: once, after the commit, and not at all when the batch or its
    // enclosing transaction rolls back. Run on SQLite only, as the Rust twins are.

    /// `appendRows` notifies once per appended row, after its commit.
    @Test("appendRows notifies once per row after its commit")
    func appendRowsNotifiesOncePerRowAfterItsCommit() async throws {
        let (storage, id) = try await makeDatasetStorage()
        let stream = storage.observer.observe(table: datasetTableName(id), events: [.insert])
        try await storage.datasetStore.appendRows(id: id, rows: datasetRows(["a", "b", "c"]))
        let changes = await rowChanges(stream, storage: storage, table: datasetTableName(id))
        #expect(changes.count == 3, "one insert notification per appended row, got \(changes.count)")
    }

    /// A dataset row whose `row_id` UUID column is its key notifies with that key.
    @Test("an appendRows notification carries the row_id key")
    func appendRowsNotificationCarriesTheRowIdKey() async throws {
        let storage = try await makeStorage(.sqlite)
        let id = UUID()
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: [.uuid("row_id"), .text("v")], primaryKeyColumn: "row_id"),
            indexes: [])
        let stream = storage.observer.observe(table: datasetTableName(id), events: [.insert])
        let key = UUID()
        try await storage.datasetStore.appendRows(id: id, rows: [
            ["row_id": TypedValue.uuid(key), "v": TypedValue.text("v")],
        ])
        let changes = await rowChanges(stream, storage: storage, table: datasetTableName(id))
        #expect(changes.map(\.rowKey) == [Optional(key)], "the notification must carry the row_id key")
    }

    /// Inside a transaction, `appendRows` notifies only once the outer transaction commits.
    @Test("appendRows inside a block notifies only after the outer commit")
    func appendRowsInsideABlockNotifiesOnlyAfterTheOuterCommit() async throws {
        let (storage, id) = try await makeDatasetStorage()
        let stream = storage.observer.observe(table: datasetTableName(id), events: [.insert])
        try await storage.transaction { _ in
            try await storage.datasetStore.appendRows(id: id, rows: datasetRows(["a", "b"]))
            // Still inside the transaction: nothing may have been delivered.
            let early = await rowChanges(stream, storage: storage, table: datasetTableName(id))
            #expect(early.isEmpty, "notifications were delivered before the outer commit: \(early.count)")
        }
        let changes = await rowChanges(stream, storage: storage, table: datasetTableName(id))
        #expect(changes.count == 2, "one notification per row after the commit, got \(changes.count)")
    }

    /// A rolled-back transaction, and a batch that fails on its own, notify nothing.
    @Test("appendRows in a rolled-back transaction notifies nothing")
    func appendRowsRolledBackNotifiesNothing() async throws {
        let (storage, id) = try await makeDatasetStorage()
        let stream = storage.observer.observe(table: datasetTableName(id), events: [.insert])
        await #expect(throws: CommitNotificationRolledBack.self) {
            try await storage.transaction { _ in
                try await storage.datasetStore.appendRows(id: id, rows: datasetRows(["a", "b"]))
                throw CommitNotificationRolledBack()
            }
        }
        // A failing batch (duplicate key on its second row) rolls back on its own.
        await #expect(throws: (any Error).self) {
            try await storage.datasetStore.appendRows(id: id, rows: datasetRows(["x", "x"]))
        }
        // A committed append after both. Delivery is in order, so anything the
        // rolled-back batches produced would have arrived before this row.
        try await storage.datasetStore.appendRows(id: id, rows: datasetRows(["m"]))
        let changes = await rowChanges(stream, storage: storage, table: datasetTableName(id))
        #expect(changes.count == 1, "observers saw rolled-back dataset rows: \(changes.count) change(s)")
        #expect(changes.first?.values?["k"] == .text("m"), "the one change must be the committed row")
    }
}

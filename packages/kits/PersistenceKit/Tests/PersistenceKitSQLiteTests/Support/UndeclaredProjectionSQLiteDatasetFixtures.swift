// UndeclaredProjectionSQLiteDatasetFixtures.swift
// UndeclaredProjectionSQLiteTests setup: the datasets, healthy and with a broken schema discovery.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

extension UndeclaredProjectionSQLiteTests {

    static let datasetSchema = DatasetSchema(columns: [
        ColumnDeclaration(name: "id", type: .text),
        ColumnDeclaration(name: "label", type: .text, nullable: true),
    ])

    static let datasetRows: [[String: TypedValue]] = [
        ["id": .text("r1"), "label": .text("alpha")],
        ["id": .text("r2"), "label": .text("beta")],
    ]

    /// A dataset with two declared columns and two rows, on a SQLite file of its own.
    /// A dataset store needs no `open`, as in DatasetStoreTests.
    func datasetWithRows() async throws -> (any DatasetStore, UUID) {
        let storage = try openStorage(PersistenceScratchDirectory.url("undeclared-projection-dataset.sqlite"))
        let ds = try storage.datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
        try await ds.appendRows(id: id, rows: Self.datasetRows)
        return (ds, id)
    }

    /// A SQLite estate holding one dataset whose schema discovery fails.
    struct BrokenDiscovery {
        /// The store that created the dataset, opened before the swap.
        let original: SQLiteStorage
        /// The estate file.
        let url: URL
        /// The dataset.
        let id: UUID
    }

    /// A dataset (`id`, `label`, no rows) whose table a second connection then
    /// replaces with a view over a table it drops, so `PRAGMA table_info` on it
    /// errors. A read of a healthy dataset cannot tell the check order apart; a
    /// dataset whose discovery fails can. The premise is proved on a fresh
    /// connection before returning. Twin of the Rust `dataset_with_broken_discovery`.
    func datasetWithBrokenDiscovery() async throws -> BrokenDiscovery {
        let url = PersistenceScratchDirectory.url("undeclared-projection-discovery.sqlite")
        let original = try openStorage(url)
        try await original.open(schema: Self.schema)
        let id = UUID()
        try await original.datasetStore.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
        let table = datasetTableName(id)
        try execRawSQL(url, """
            CREATE TABLE "gone"("x" TEXT);
            DROP TABLE "\(table)";
            CREATE VIEW "\(table)" AS SELECT "x" AS "id", "x" AS "label" FROM "gone";
            DROP TABLE "gone";
            """)
        let premise = await thrownStorageError { try execRawSQL(url, #"PRAGMA table_info("\#(table)")"#) }
        #expect(undeclaredProjectionBackendErrorText(premise)?.contains("no such table: main.gone") == true,
                "premise: schema discovery on the broken view must fail: \(String(describing: premise))")
        return BrokenDiscovery(original: original, url: url, id: id)
    }
}

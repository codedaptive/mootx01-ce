import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteIsTextCheckOrderIntegrationTests {
    static let itemsSchema = SchemaDeclaration(
        kitID: "SQLiteIsTextCheckOrder",
        version: 1,
        tables: [TableDeclaration(name: "items", columns: [.text("id"), .text("label")], primaryKey: ["id"])]
    )

    static let byID = [OrderClause(column: Column(table: "items", name: "id"))]

    static let ghost = StorageError.undeclaredColumn(table: "items", column: "ghost")

    func reopenedAfterRawSQL(_ name: String, _ sql: String) async throws -> SQLiteStorage {
        let url = PersistenceScratchDirectory.url(name)
        let first = try SQLiteStorage(configuration: Self.configuration(url))
        try await first.open(schema: Self.itemsSchema)
        _ = try await first.rowStore.insert(table: "items", values: ["id": .text("r1"), "label": .text("alpha")])
        await first.close()
        try Self.execute(sql, at: url)
        let reopened = try SQLiteStorage(configuration: Self.configuration(url))
        try await reopened.open(schema: Self.itemsSchema)
        return reopened
    }

    func storeWithGhostColumn() async throws -> SQLiteStorage {
        try await reopenedAfterRawSQL(
            "is-text-ghost-column.sqlite",
            #"ALTER TABLE "items" ADD COLUMN "ghost" TEXT; UPDATE "items" SET "ghost" = 'planted';"#)
    }

    func storeWithUndeclaredTable() async throws -> SQLiteStorage {
        try await reopenedAfterRawSQL(
            "is-text-loose-table.sqlite",
            #"CREATE TABLE "loose" ("note" TEXT); INSERT INTO "loose" ("note") VALUES ('x');"#)
    }

    func datasetWithRows() async throws -> (SQLiteStorage, any DatasetStore, UUID) {
        let storage = try SQLiteStorage(configuration: Self.configuration(
            PersistenceScratchDirectory.url("is-text-dataset.sqlite")))
        let ds = try storage.datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: DatasetSchema(columns: [
            ColumnDeclaration(name: "id", type: .text),
            ColumnDeclaration(name: "label", type: .text, nullable: true),
        ]), indexes: [])
        try await ds.appendRows(id: id, rows: [["id": .text("r1"), "label": .text("alpha")]])
        return (storage, ds, id)
    }
}

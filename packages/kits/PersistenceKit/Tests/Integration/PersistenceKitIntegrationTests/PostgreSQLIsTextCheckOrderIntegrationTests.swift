import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLIsTextCheckOrderIntegrationTests {
    @Test(.freshPostgreSQLDatabase) func postgresDatasetReadsCheckTheProjectionBeforeIsText() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1)))
        let ds = try storage.datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: DatasetSchema(columns: [
            ColumnDeclaration(name: "id", type: .text),
            ColumnDeclaration(name: "label", type: .text, nullable: true),
        ]), indexes: [])
        try await ds.appendRows(id: id, rows: [["id": .text("r1"), "label": .text("alpha")]])
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
            _ = try await ds.queryRows(
                id: id, predicate: .isText(Column(table: "", name: "nope")), orderBy: [], limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }
}

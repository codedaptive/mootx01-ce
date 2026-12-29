import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import PersistenceKitTestSupport

extension SchemaKitRenameTests {

    func makeStorage() throws -> SQLiteStorage {
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("test.sqlite"), busyTimeout: 5.0)
        ))
    }

    func ladder(kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: 3,
            tables: [
                TableDeclaration(
                    name: "rename_probe",
                    columns: [.uuid("id"), .text("note")],
                    primaryKey: ["id"]
                )
            ],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: []),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .custom(
                        sqlite: "INSERT INTO \"rename_probe\" (\"id\", \"note\") VALUES ('\(UUID().uuidString)', 'ladder ran')",
                        postgresql: nil),
                ]),
            ]
        )
    }

    func probeRows(_ storage: SQLiteStorage) async throws -> Int {
        try await storage.rowStore.query(table: "rename_probe").count
    }

    struct RenameRollback: Error {}

    static let baseTables: [TableDeclaration] = [
        TableDeclaration(name: "drawers", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
        TableDeclaration(name: "nodes", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
    ]

    static func baseLayout(kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: baseTables)
    }

    static func changedLayout(kitID: String, version: Int) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: [
                TableDeclaration(
                    name: "drawers",
                    columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true)],
                    primaryKey: ["id"]
                ),
                TableDeclaration(name: "nodes", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
            ],
            migrations: [
                Migration(fromVersion: version - 1, toVersion: version, operations: [
                    .addColumn(table: "drawers", column: .uuid("ref_id", nullable: true)),
                ]),
            ]
        )
    }

    static func addedTableLayout(kitID: String, version: Int) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: baseTables + [
                TableDeclaration(name: "extra", columns: [.uuid("id"), .text("note")], primaryKey: ["id"]),
            ],
            indices: [IndexDeclaration(name: "extra_note", table: "extra", columns: ["note"])],
            migrations: [Migration(fromVersion: version - 1, toVersion: version, operations: [])]
        )
    }
}

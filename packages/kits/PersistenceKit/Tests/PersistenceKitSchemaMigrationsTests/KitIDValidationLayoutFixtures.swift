import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension SQLiteKitIDValidationTests {

    static func probeLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: "ProbeKit", version: 1, tables: [refusedNarrow])
    }

    static func baseLayout(_ kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: [drawersBase])
    }

    static func changedLayout(_ kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [drawersChanged], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "drawers", column: .uuid("ref_id", nullable: true)),
            ]),
        ])
    }

    static func validTable(_ index: Int) -> TableDeclaration {
        TableDeclaration(name: "kit_id_probe_\(index)", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
    }

    enum Route: CaseIterable {
        case opening, openingExisting, migrating

        func run(_ storage: SQLiteStorage, _ schema: SchemaDeclaration) async throws {
            switch self {
            case .opening: try await storage.open(schema: schema)
            case .openingExisting: try await storage.openExisting(schema: schema)
            case .migrating: try await storage.migrate(to: schema)
            }
        }
    }

    static func acceptable(_ route: Route, kitID: String) -> SchemaDeclaration {
        switch route {
        case .openingExisting:
            return SchemaDeclaration(kitID: kitID, version: 0, tables: [])
        case .opening, .migrating:
            return SchemaDeclaration(kitID: kitID, version: 1, tables: [refusedWide])
        }
    }
}

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport

extension ForeignWriteGateMigrationTests {

    static let hopV1 = SchemaDeclaration(kitID: "ForeignWriteGateHop", version: 1,
        tables: [TableDeclaration(name: "hop_items",
            columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])])

    static func hopV2(failing: Bool) -> SchemaDeclaration {
        var ops: [SchemaOperation] = [.addColumn(table: "hop_items", column: .text("extra", nullable: true))]
        if failing { ops.append(.custom(sqlite: "INSERT INTO no_such_table VALUES (1)", postgresql: nil)) }
        return SchemaDeclaration(kitID: "ForeignWriteGateHop", version: 2,
            tables: [TableDeclaration(name: "hop_items",
                columns: [.uuid("id"), .text("val", nullable: true), .text("extra", nullable: true)],
                primaryKey: ["id"])],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: ops)])
    }

    func hasExtraColumn(_ storage: any Storage) async -> Bool {
        (try? await storage.rowStore.insert(table: "hop_items",
            values: ["id": .uuid(UUID()), "val": .text("probe"), "extra": .text("x")])) != nil
    }
}

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

enum MigrationLayouts {

    static let kitID = "MigrateOwner"
    static let tableList = "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name"
    static let recordsColumns = "SELECT name FROM pragma_table_info('records') ORDER BY cid"

    static let refID = UUID(uuidString: "5E1F0000-0000-4000-8000-000000000001")!

    static let baseRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    static let changedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true)],
        primaryKey: ["id"])

    static let reopenedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), .uuid("ref_id")], primaryKey: ["id"])

    static let sideTable = TableDeclaration(
        name: "side_table", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    static let scoreColumn = ColumnDeclaration(
        name: "score", type: .int, nullable: false, defaultValue: .int(0))

    static let pinnedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), scoreColumn, .uuid("ref_id")],
        primaryKey: ["id"])

    static let laterRecords = TableDeclaration(
        name: "records",
        columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true), scoreColumn, .uuid("tag")],
        primaryKey: ["id"])

    static let linkedTable = TableDeclaration(
        name: "linked", columns: [.uuid("id"), .uuid("ref_id", nullable: true)], primaryKey: ["id"])

    static let otherLinked = TableDeclaration(
        name: "linked", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
}

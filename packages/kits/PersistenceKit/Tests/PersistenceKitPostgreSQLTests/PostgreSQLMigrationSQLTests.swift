// PostgreSQLMigrationSQLTests.swift
//
// The SQL each declared migration operation issues on PostgreSQL
// (PERSISTENCEKIT_SPEC I-7), against the shared fixture
// Tests/Conformance/postgres_migration_sql.tsv. Each label builds the same operation
// and reads the same file, so the statements issued are fixed. Unit cases at the SQL
// seam; they need no server.

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import Testing

@Suite("PostgreSQL migration operations: shared fixture")
struct PostgreSQLMigrationSQLTests {

    /// label -> the fixture's statements in index order; nil for 'error'.
    private static func fixture() throws -> [(label: String, statements: [String]?)] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/postgres_migration_sql.tsv")
            .standardizedFileURL
        var out: [(label: String, statements: [String]?)] = []
        for line in try String(contentsOf: url, encoding: .utf8).split(separator: "\n") {
            guard !line.hasPrefix("#"), !line.isEmpty else { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            try #require(f.count == 3, "fixture row has three fields: \(line)")
            if out.last?.label != f[0] { out.append((f[0], [])) }
            switch f[2] {
            case "error": out[out.count - 1].statements = nil
            case "-": break
            default:
                var statements = try #require(out[out.count - 1].statements, "statement after error")
                #expect(f[1] == String(statements.count), "index order: \(line)")
                statements.append(f[2].replacingOccurrences(of: "\\n", with: "\n"))
                out[out.count - 1].statements = statements
            }
        }
        return out
    }

    /// The table `rebuild_table` names: two non-nullable columns and one
    /// nullable one. The other cases do not read the schema.
    private static let schema = SchemaDeclaration(
        kitID: "MigrationSQL",
        version: 2,
        tables: [
            TableDeclaration(
                name: "mig_items",
                columns: [.uuid("id"), .text("name"), .text("note", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// The operation each fixture label names.
    private static func operation(_ label: String) throws -> SchemaOperation {
        switch label {
        case "create_table":
            return .createTable(TableDeclaration(
                name: "mig_new",
                columns: [
                    .uuid("id"),
                    ColumnDeclaration(name: "label", type: .text, defaultValue: .text("it's")),
                    .int("score", nullable: true),
                    ColumnDeclaration(name: "flag", type: .bool, defaultValue: .bool(true)),
                    // A timestamp default is NULL in `literalSQL`.
                    ColumnDeclaration(
                        name: "seen_at", type: .timestamp, nullable: true,
                        defaultValue: .timestamp(Date(timeIntervalSince1970: 0))
                    )
                ],
                primaryKey: ["id"],
                appendOnly: true
            ))
        case "drop_table": return .dropTable(name: "mig_old")
        case "add_column":
            return .addColumn(table: "mig_items", column: ColumnDeclaration(name: "score", type: .int, defaultValue: .int(0)))
        case "add_column_nullable":
            return .addColumn(table: "mig_items", column: .text("tag", nullable: true))
        // The bitmap factory carries a 0 default in both ports.
        case "add_column_bitmap":
            return .addColumn(table: "mig_items", column: .bitmap("flags"))
        case "add_column_float":
            return .addColumn(table: "mig_items", column: ColumnDeclaration(name: "weight", type: .float, defaultValue: .float(0.5)))
        case "drop_column": return .dropColumn(table: "mig_items", columnName: "note")
        case "rename_column": return .renameColumn(table: "mig_items", from: "note", to: "remark")
        case "add_index":
            return .addIndex(IndexDeclaration(
                name: "idx_mig_items_name_note", table: "mig_items", columns: ["name", "note"], unique: true
            ))
        case "drop_index": return .dropIndex(name: "idx_mig_old")
        case "custom":
            return .custom(sqlite: "UPDATE mig_items SET name = 'sqlite'", postgresql: "UPDATE \"mig_items\" SET \"name\" = 'pg'")
        case "custom_sqlite_only":
            return .custom(sqlite: "UPDATE mig_items SET name = 'sqlite'", postgresql: nil)
        case "rebuild_table": return .rebuildTable(name: "mig_items")
        case "rebuild_table_undeclared": return .rebuildTable(name: "mig_ghost")
        default:
            Issue.record("fixture label without an operation: \(label)")
            throw StorageError.invalidQuery(detail: label)
        }
    }

    /// Every one of the nine operations, as the fixture states it.
    @Test func everyOperationIssuesTheFixtureStatements() throws {
        let rows = try Self.fixture()
        let labels = rows.map(\.label)
        for kind in ["create_table", "drop_table", "add_column", "drop_column", "rename_column",
                     "add_index", "drop_index", "custom", "rebuild_table"] {
            #expect(labels.contains(kind), "fixture covers \(kind)")
        }
        for row in rows {
            let op = try Self.operation(row.label)
            if let expected = row.statements {
                #expect(try PostgreSQLBackend.operationSQL(op, schema: Self.schema) == expected, "\(row.label)")
            } else {
                #expect(throws: StorageError.self, "\(row.label): an undeclared table is refused") {
                    try PostgreSQLBackend.operationSQL(op, schema: Self.schema)
                }
            }
        }
    }
}

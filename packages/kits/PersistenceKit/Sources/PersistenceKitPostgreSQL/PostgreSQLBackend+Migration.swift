// PostgreSQLBackend+Migration.swift
//
// PostgreSQLBackend migration operations and their SQL.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    package func applyOperation(_ op: SchemaOperation, schema: SchemaDeclaration, connection: PostgresConnection) async throws {
        for statement in try Self.operationSQL(op, schema: schema) {
            try await connection.executeSimple(statement, logger: logger)
        }
    }

    /// The statements one declared migration operation issues, in order.
    /// Pure, so a unit test reads it without a server.
    /// The Rust port's `migration_operation_sql` is its twin; the shared fixture
    /// `Tests/Conformance/postgres_migration_sql.tsv` pins both ports' text.
    /// - createTable: the shared append-only function (idempotent), CREATE
    ///   TABLE IF NOT EXISTS, and the append-only triggers.
    /// - dropTable / dropIndex: IF EXISTS. addIndex: IF NOT EXISTS.
    /// - addColumn / dropColumn: IF NOT EXISTS / IF EXISTS (SPEC I-7b).
    /// - renameColumn: a plain RENAME COLUMN.
    /// - custom: the `postgresql` text when present, nothing otherwise.
    /// - rebuildTable: PostgreSQL alters constraints in place, so every
    ///   declared non-nullable column is set NOT NULL (idempotent when it
    ///   already is). See `SchemaOperation.rebuildTable`. A table the schema
    ///   does not declare is refused.
    static func operationSQL(_ op: SchemaOperation, schema: SchemaDeclaration) throws -> [String] {
        switch op {
        case .createTable(let decl):
            return [PostgreSQLSchemaEmitter.appendOnlyFunctionSQL, PostgreSQLSchemaEmitter.createTableSQL(decl)]
                + PostgreSQLSchemaEmitter.appendOnlyTriggerStatements(decl)
        case .dropTable(let name):
            return [PostgreSQLSchemaEmitter.dropTableSQL(name)]
        case .addColumn(let t, let c):
            return [PostgreSQLSchemaEmitter.addColumnSQL(table: t, column: c)]
        case .dropColumn(let t, let name):
            return [PostgreSQLSchemaEmitter.dropColumnSQL(table: t, columnName: name)]
        case .renameColumn(let t, let from, let to):
            return [PostgreSQLSchemaEmitter.renameColumnSQL(table: t, from: from, to: to)]
        case .addIndex(let idx):
            return [try PostgreSQLSchemaEmitter.createIndexSQL(idx, schema: schema)]
        case .dropIndex(let name):
            return [PostgreSQLSchemaEmitter.dropIndexSQL(name)]
        case .custom(_, let pg):
            return pg.map { [$0] } ?? []
        case .rebuildTable(let name):
            guard let declared = schema.tables.first(where: { $0.name == name }) else {
                throw StorageError.invalidQuery(detail: "rebuildTable: table \(name) is not declared")
            }
            return declared.columns.filter { !$0.nullable }.map {
                "ALTER TABLE \(SQLQuoting.identifier(name)) ALTER COLUMN \(SQLQuoting.identifier($0.name)) SET NOT NULL"
            }
        }
    }
}

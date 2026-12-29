// SchemaDeclaration+Validation.swift
//
// The identifier and kit-ID check of a schema declaration.

import Foundation

public extension SchemaDeclaration {
    /// Checks every SQL identifier this declaration carries against
    /// `validateSQLIdentifier` and throws on the first one that fails: table
    /// names, column names, index names and, for migrations, the names each
    /// operation carries. After that complete walk, checks that `kitID` is
    /// non-empty printable ASCII (UTF-8 bytes 0x21 through 0x7E inclusive).
    /// Kit IDs allow punctuation and are never normalized or trimmed.
    ///
    /// Every registration entry (`open(schema:)`, `openExisting(schema:)`,
    /// `migrate(to:)`, the ladder replay) calls this FIRST, before any SQL runs
    /// and before any state is merged or created. An identifier or kit-ID refusal
    /// creates no table and leaves the ledger, declarations, ownership and rows
    /// unchanged. Registration wrappers retain their success-or-failure present-read
    /// cache eviction. A later refusal or first-hop failure preserves registered
    /// declarations; each committed hop publishes its layout before the next runs.
    /// The DDL emitters still quote every name through `SQLQuoting.identifier`;
    /// this check is the second layer that keeps the names inside the closed
    /// alphabet (see SQLIdentifierValidator.swift).
    ///
    /// Validation order, stopping at the first failure. A failing SQL identifier
    /// is the error payload:
    /// 1. `tables` in declaration order. Per table: its name, its columns, its
    ///    generated columns (the column's name, then every column its
    ///    expression reads), its primary key columns, its unique-constraint
    ///    columns.
    /// 2. `indices` in declaration order. Per index: its name, its table, its
    ///    columns.
    /// 3. `migrations` in array order, each operation in array order:
    ///    `createTable` the table as in step 1; `dropTable` / `rebuildTable`
    ///    the table name; `addColumn` the table then the column's name;
    ///    `dropColumn` the table then the column; `renameColumn` the table,
    ///    `from`, then `to`; `addIndex` the index as in step 2; `dropIndex`
    ///    the index name. `custom` carries opaque per-backend SQL that is not
    ///    read, so it is skipped.
    /// 4. `kitID`, after every SQL identifier has passed.
    ///
    /// - Throws: `StorageError.invalidIdentifier(name:)` for the first failing
    ///   SQL identifier, or `StorageError.constraintViolation(detail:)` for an
    ///   invalid kit ID.
    func validateTableNames() throws {
        for table in tables { try Self.validateIdentifiers(of: table) }
        for index in indices { try Self.validateIdentifiers(of: index) }
        for migration in migrations {
            for operation in migration.operations {
                switch operation {
                case .createTable(let declaration):
                    try Self.validateIdentifiers(of: declaration)
                case .dropTable(let name):
                    try validateSQLIdentifier(name)
                case .addColumn(let table, let column):
                    try validateSQLIdentifier(table)
                    try validateSQLIdentifier(column.name)
                case .dropColumn(let table, let columnName):
                    try validateSQLIdentifier(table)
                    try validateSQLIdentifier(columnName)
                case .renameColumn(let table, let from, let to):
                    try validateSQLIdentifier(table)
                    try validateSQLIdentifier(from)
                    try validateSQLIdentifier(to)
                case .addIndex(let index):
                    try Self.validateIdentifiers(of: index)
                case .dropIndex(let name):
                    try validateSQLIdentifier(name)
                case .rebuildTable(let name):
                    try validateSQLIdentifier(name)
                case .custom:
                    break
                }
            }
        }
        try validateKitID(kitID)
    }

    /// A table's own name and every column name its declaration spells out,
    /// including the columns a key, a unique constraint or a generated
    /// expression refers to (each of those is interpolated into the DDL).
    private static func validateIdentifiers(of table: TableDeclaration) throws {
        try validateSQLIdentifier(table.name)
        for column in table.columns { try validateSQLIdentifier(column.name) }
        for generated in table.generatedColumns {
            try validateSQLIdentifier(generated.name)
            try validateColumnReferences(in: generated.expression)
        }
        for column in table.primaryKey { try validateSQLIdentifier(column) }
        for constraint in table.uniqueConstraints {
            for column in constraint { try validateSQLIdentifier(column) }
        }
    }

    /// An index's name, the table it sits on, and every column it lists.
    private static func validateIdentifiers(of index: IndexDeclaration) throws {
        try validateSQLIdentifier(index.name)
        try validateSQLIdentifier(index.table)
        for column in index.columns { try validateSQLIdentifier(column) }
    }

    /// Every `.column` name a generated-column expression reads, left to right.
    private static func validateColumnReferences(in expression: GeneratedExpression) throws {
        switch expression {
        case .column(let name):
            try validateSQLIdentifier(name)
        case .literal:
            break
        case .bitAnd(let lhs, let rhs), .bitOr(let lhs, let rhs), .bitXor(let lhs, let rhs),
             .equal(let lhs, let rhs), .notEqual(let lhs, let rhs):
            try validateColumnReferences(in: lhs)
            try validateColumnReferences(in: rhs)
        case .shiftRight(let inner, _), .shiftLeft(let inner, _):
            try validateColumnReferences(in: inner)
        }
    }
}

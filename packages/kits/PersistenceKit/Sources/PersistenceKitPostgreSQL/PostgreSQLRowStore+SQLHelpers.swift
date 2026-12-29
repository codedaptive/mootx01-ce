// PostgreSQLRowStore+SQLHelpers.swift
//
// PostgreSQLRowStore value binding and predicate SQL helpers.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    /// The value a RowStore write binds for `column` of `table`.
    ///
    /// On a row-encrypting estate, a sealed `.blob` bound for a protected
    /// column binds as `.text("\x" + lowercase hex)`: protected columns are
    /// TEXT on PostgreSQL, and a bytea parameter there is stored as
    /// session-dependent text that reads back unopened. `decryptedForRead`
    /// opens exactly this form, and lowercase hex keeps byte order under
    /// COLLATE "C" (B-4). The schema is nil before open, so the column counts
    /// as text unless the schema declares it, regular or generated, with
    /// another type. Every other value binds unchanged.
    static func bindValue(
        schema: SchemaDeclaration?, table: String, column: String, value: TypedValue,
        config: EstateEncryptionConfig
    ) -> TypedValue {
        guard config.usesRowCrypto,
              case .blob(let bytes) = value,
              rowCryptoProtectedColumns(for: table).contains(column),
              !declaresNonTextColumn(schema: schema, table: table, column: column) else {
            return value
        }
        return .text("\\x" + bytes.map { String(format: "%02x", $0) }.joined())
    }

    /// Whether the schema declares `column` of `table`, regular or generated, with a type other than text.
    private static func declaresNonTextColumn(schema: SchemaDeclaration?, table: String, column: String) -> Bool {
        guard let declaration = schema?.tables.first(where: { $0.name == table }) else { return false }
        return declaration.columns.contains { $0.name == column && $0.type != .text }
            || declaration.generatedColumns.contains { $0.name == column && $0.type != .text }
    }

    /// Whether the table declares a regular or generated text column.
    static func declaredTextColumn(schema: SchemaDeclaration?, table: String, column: String) -> Bool {
        guard let declaration = schema?.tables.first(where: { $0.name == table }) else { return false }
        return declaration.columns.contains { $0.name == column && $0.type == .text }
            || declaration.generatedColumns.contains { $0.name == column && $0.type == .text }
    }

    /// Compile a RowStore predicate with a custom $-index start for UPDATE statements.
    ///
    /// Range filters on declared text use COLLATE "C" to agree with B-4's
    /// byte-order ORDER BY. Only columns declared as text receive COLLATE because
    /// PostgreSQL refuses it on non-collatable types. A btree index with a
    /// different collation does not serve a COLLATE "C" range. `.literal` keeps its literal rendering to match
    /// partial-index DDL rather than applying this range collation.
    ///
    /// Throws `StorageError.invalidIdentifier` for predicate column names
    /// outside `[A-Za-z_][A-Za-z0-9_]*`.
    static func rowWhereSQL(
        _ predicate: StoragePredicate,
        schema: SchemaDeclaration?,
        table: String,
        startIndex: Int,
        bindings: inout [TypedValue]
    ) throws -> String {
        try validateTextPredicateColumns(table: table, predicate: predicate) {
            declaredColumnType(schema: schema?.tables.first { $0.name == table }, columnName: $0)
        }
        let compiled = try PostgreSQLPredicateCompiler.compile(predicate) { column in
            declaredTextColumn(schema: schema, table: table, column: column)
        }
        bindings.append(contentsOf: compiled.bindings)
        // $1 → $\(startIndex), $2 → $\(startIndex+1), ...; UPDATE passes the SET count + 1.
        return renumberPlaceholders(compiled.sql, count: compiled.bindings.count, startIndex: startIndex)
    }
}

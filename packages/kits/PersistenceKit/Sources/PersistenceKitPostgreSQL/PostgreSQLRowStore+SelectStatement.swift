// PostgreSQLRowStore+SelectStatement.swift
//
// The SELECT that PostgreSQLRowStore's query and querySkipCorrupt share.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    /// Build the SELECT that `query` and `querySkipCorrupt` share: the select
    /// list, the compiled predicate with its bindings, ORDER BY, LIMIT and
    /// OFFSET.
    ///
    /// A nil or empty `projection` is the full read: the declared column list
    /// (or `*` for a table with no declaration). A non-empty `projection`
    /// selects only the named columns, so an unnamed column is never sent off
    /// the server and never decoded (the no-blob read, as SQLite and the Rust
    /// port project). A name the table's declaration does not carry fails the
    /// whole read with `undeclaredColumn` before any SQL is built; a table with
    /// no declaration selects a constant instead (see below). Returns the declarations of exactly the columns the SELECT
    /// returns, for `decodeRow`, and whether the key-identifier column was
    /// added on the caller's behalf, for the caller to strip.
    func selectStatement(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        projection: [String]?
    ) async throws -> (
        sql: String, bindings: [TypedValue], columns: [ColumnDeclaration], injectedKeyID: Bool
    ) {
        // SQL-identifier injection guard: validate the table
        // name before it is interpolated into the SELECT statement.
        try validateSQLIdentifier(table)
        // Every projected name is interpolated into the SELECT list. The shared
        // check validates each as an identifier and then refuses any name the
        // table's declaration does not carry (`undeclaredColumn`, S-190), before
        // keyID is added below and before any SQL is built, as SQLite does.
        // `decodeCell` needs the declared type of every column it reads, which
        // is why a name with no declaration is refused rather than selected and
        // left undecoded. A nil `declaredSet` is a table with no declaration:
        // the check passes and the read stays as it is for such a table below.
        let declaredSet = await backend.projectableColumnNames(for: table)
        try validateProjectedColumns(
            table: table, columns: projection ?? [], declared: declaredSet)
        let declared = await backend.columns(for: table)
        let schema = await backend.schemaDeclaration
        let columns: [ColumnDeclaration]
        let colSelect: String
        var injectedKeyID = false
        if let projection, !projection.isEmpty {
            let declaredNames = Set(declared.map(\.name))
            // The check passed, so on a declared table every name in
            // `projection` is declared and all of them are selected. A table
            // with no declaration has no column types to decode with, so
            // nothing is selected from it by name.
            var selected = declaredSet == nil ? [] : projection
            // Key-identifier augmentation: `decryptedForRead` cannot open a
            // sealed value without the row's keyID, and a caller's projection
            // has no reason to know that. When the projection reads a protected
            // column on an encrypting estate but omits keyID, select it anyway
            // and strip it from the returned row, so the projection contract
            // is unchanged. It rides along only when the table declares it:
            // the store's own addition is never checked against the
            // declaration, and an undeclared keyID has no type to decode with.
            if declaredNames.contains(rowCryptoKeyIDColumn),
               rowCryptoProjectionNeedsKeyID(
                   table: table, columns: selected, config: backend.encryptionConfig) {
                selected.append(rowCryptoKeyIDColumn)
                injectedKeyID = true
            }
            let selectedNames = Set(selected)
            columns = declared.filter { selectedNames.contains($0.name) }
            // On a table with no declaration nothing is selected by name.
            // PostgreSQL permits an empty target list. Selecting the constant 1
            // here preserves the undeclared-table empty-row behavior: filtering,
            // ordering and pagination still apply, and each matched row decodes
            // as an empty dictionary because `columns` is empty, as in a full read.
            colSelect = selected.isEmpty ? "1" : selected.map { "\"\($0)\"" }.joined(separator: ", ")
        } else {
            columns = declared
            colSelect = declared.isEmpty ? "*" : declared.map { "\"\($0.name)\"" }.joined(separator: ", ")
        }
        var sql = "SELECT \(colSelect) FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let p = predicate {
            // rowWhereSQL throws — predicate column names are
            // validated inside the compiler.
            let where_ = try Self.rowWhereSQL(
                p, schema: schema, table: table, startIndex: 1, bindings: &bindings)
            sql += " WHERE \(where_)"
        }
        if !orderBy.isEmpty {
            // Validate every ORDER BY name before interpolating it into SQL.
            // Declared text (including generated columns) uses C collation for
            // byte order of the stored value, including Mode 2 ciphertext,
            // whatever the database collation. Plaintext in a UTF8 database
            // matches InMemory I-26 and SQLite BINARY.
            // Look up the full declaration: ordering may name an unselected column.
            // Only text: PostgreSQL refuses COLLATE on non-collatable types.
            // A default-collation index does not serve a COLLATE "C" ORDER BY.
            let parts = try orderBy.map { clause -> String in
                try validateSQLIdentifier(clause.column.name)
                let dir = clause.direction == .ascending ? "ASC" : "DESC"
                if Self.declaredTextColumn(schema: schema, table: table, column: clause.column.name) {
                    return "\"\(clause.column.name)\" COLLATE \"C\" \(dir)"
                }
                return "\"\(clause.column.name)\" \(dir)"
            }
            sql += " ORDER BY " + parts.joined(separator: ", ")
        }
        // A negative limit means no limit and a negative offset means none, as
        // SQLite reads them and InMemory applies them (PERSISTENCEKIT_SPEC B-4);
        // PostgreSQL rejects `LIMIT -n` / `OFFSET -n`, so they are left out.
        if let lim = limit, lim >= 0 { sql += " LIMIT \(lim)" }
        if let off = offset, off > 0 { sql += " OFFSET \(off)" }
        return (sql, bindings, columns, injectedKeyID)
    }
}

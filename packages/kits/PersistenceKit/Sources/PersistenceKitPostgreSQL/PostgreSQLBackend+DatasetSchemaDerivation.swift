// PostgreSQLBackend+DatasetSchemaDerivation.swift
//
// PostgreSQLBackend dataset schema recovery from the catalog (D8).

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: deriveDatasetSchema (D8)

    /// Derive a `DatasetSchema` from the Postgres catalog for a table that is
    /// absent from the in-process schema cache (e.g. after process restart).
    ///
    /// Queries `information_schema.columns` (excluding the synthetic `__ds_pk`
    /// identity column) to recover column names, types, and nullability. Queries
    /// `information_schema.key_column_usage` to recover the declared PRIMARY KEY
    /// column, if any. The `__ds_pk` PK column name signals a synthetic key
    /// (`primaryKeyColumn = nil`); any other name is the user-declared key.
    ///
    /// Uses the caller-supplied connection so schema derivation and the subsequent
    /// main query share one connection checkout from the pool.
    ///
    /// Fail-closed semantics:
    /// - Throws `backendError` if the table has no user columns (table absent).
    /// - Throws `backendError` for any unrecognised `data_type` string — signals
    ///   a schema mismatch (we never emit unknown type strings ourselves).
    func deriveDatasetSchema(
        tableName: String,
        connection: PostgresConnection
    ) async throws -> DatasetSchema {
        // Step 1 — fetch ordered user columns, excluding the synthetic PK column.
        // `current_schema()` scopes to the estate schema the connection's
        // search_path is pinned to (`PostgreSQLStorage.estateSchemaName`), so
        // a same-named table in `public` or another schema is never read.
        let colSQL = """
        SELECT column_name, data_type, is_nullable
        FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = $1
          AND column_name != '__ds_pk'
        ORDER BY ordinal_position
        """
        let colRows = try await connection.executeParameterized(
            colSQL, bindings: [.text(tableName)], logger: logger
        )

        var columns: [ColumnDeclaration] = []
        for try await row in colRows {
            let access = row.makeRandomAccess()
            let name = (try? access["column_name"].decode(String.self, context: .default)) ?? ""
            let dataType = (try? access["data_type"].decode(String.self, context: .default)) ?? ""
            let isNullable = (try? access["is_nullable"].decode(String.self, context: .default)) ?? "NO"

            guard let colType = pgTypeToColumnType(dataType) else {
                throw StorageError.backendError(
                    underlying: "deriveDatasetSchema: unrecognised data_type \"\(dataType)\" "
                        + "for column \"\(name)\" in \(tableName)"
                )
            }
            columns.append(ColumnDeclaration(
                name: name,
                type: colType,
                nullable: isNullable == "YES"
            ))
        }

        guard !columns.isEmpty else {
            throw StorageError.backendError(
                underlying: "deriveDatasetSchema: table \(tableName) not found or "
                    + "has no user columns (information_schema returned empty)"
            )
        }

        // Step 2 — recover the declared PRIMARY KEY column, if any.
        // PK column name `__ds_pk` → synthetic key → primaryKeyColumn = nil.
        // Any other name → user-declared PK → primaryKeyColumn = name.
        let pkSQL = """
        SELECT kcu.column_name
        FROM information_schema.table_constraints tc
        JOIN information_schema.key_column_usage kcu
          ON tc.constraint_name = kcu.constraint_name
         AND tc.table_schema    = kcu.table_schema
        WHERE tc.constraint_type = 'PRIMARY KEY'
          AND tc.table_schema    = current_schema()
          AND tc.table_name      = $1
        """
        let pkRows = try await connection.executeParameterized(
            pkSQL, bindings: [.text(tableName)], logger: logger
        )

        var primaryKeyColumn: String? = nil
        for try await row in pkRows {
            let access = row.makeRandomAccess()
            let pkCol = (try? access["column_name"].decode(String.self, context: .default)) ?? ""
            // Synthetic key: __ds_pk → no declared PK column.
            if pkCol != "__ds_pk" { primaryKeyColumn = pkCol }
            break
        }

        return DatasetSchema(columns: columns, primaryKeyColumn: primaryKeyColumn)
    }
}

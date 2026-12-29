import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgresConnection {

    package func executeSimple(_ sql: String, logger: Logger, undefinedColumn: StorageError? = nil) async throws {
        #if DEBUG
        SQLStatementRecorder.current?.record(sql)
        #endif
        let rows: PostgreSQLRows
        do {
            rows = PostgreSQLRows(
                base: try await self.query(PostgresQuery(unsafeSQL: sql), logger: logger), sql: sql)
        } catch {
            if let undefinedColumn, let pg = error as? PSQLError, pg.serverInfo?[.sqlState] == "42703" {
                PostgreSQLTransactionState.current?.markStatementFailed(undefinedColumn)
                throw undefinedColumn
            }
            let failure = postgresStorageError(error, context: "PG exec failed", sql: sql)
            PostgreSQLTransactionState.current?.markStatementFailed(failure)
            throw failure
        }
        for try await _ in rows {}
    }

    package func executeParameterized(_ sql: String, bindings: [TypedValue], logger: Logger) async throws -> PostgreSQLRows {
        var query = PostgresQuery(unsafeSQL: sql)
        do {
            query.binds = try makeBindings(bindings)
        } catch {
            let failure = postgresStorageError(error, context: "PG bind failed", sql: sql)
            PostgreSQLTransactionState.current?.markStatementFailed(failure)
            throw failure
        }
        do {
            #if DEBUG
            SQLStatementRecorder.current?.record(sql)
            #endif
            return PostgreSQLRows(base: try await self.query(query, logger: logger), sql: sql)
        } catch {
            let failure = postgresStorageError(error, context: "PG query failed", sql: sql)
            PostgreSQLTransactionState.current?.markStatementFailed(failure)
            throw failure
        }
    }

    package func executeCountingReturnedRows(_ sql: String, bindings: [TypedValue], logger: Logger) async throws -> Int {
        var count = 0
        for try await _ in try await executeParameterized(sql, bindings: bindings, logger: logger) { count += 1 }
        return count
    }

    func executeReturningRowKeys(
        _ sql: String, bindings: [TypedValue], table: String,
        columns: [ColumnDeclaration], keyColumn: String, primaryKey: [String], logger: Logger
    ) async throws -> (count: Int, keys: [RowKey]) {
        var count = 0
        var keys: [RowKey] = []
        let integerKey = RowKeyDerivation.isIntegerKey(primaryKey: primaryKey, columns: columns)
        for try await row in try await executeParameterized(sql, bindings: bindings, logger: logger) {
            count += 1
            guard let value = try returnedKeyValue(
                row.makeRandomAccess()[keyColumn], integerKey: integerKey, table: table, column: keyColumn),
                let key = PostgreSQLRowKey.returned(primaryKey: primaryKey, columns: columns, value: value)
            else { continue }
            keys.append(key)
        }
        return (count, keys)
    }

    private func returnedKeyValue(
        _ cell: PostgresRandomAccessRow.Element, integerKey: Bool, table: String, column: String
    ) throws -> TypedValue? {
        if cell.dataType == .uuid { return try decodeCell(cell, type: .uuid, table: table, column: column) }
        if postgresServerTypes(readAs: .text).contains(cell.dataType) {
            return try decodeCell(cell, type: .text, table: table, column: column)
        }
        guard integerKey, [PostgresDataType.int2, .int4, .int8].contains(cell.dataType) else { return nil }
        do {
            return try cell.decode(Int64?.self, context: .default).map(TypedValue.int)
        } catch {
            throw StorageError.corruptStoredValue(
                table: table, column: column, storedText: "postgres read failed: decode error as int")
        }
    }

    func executeReturningUpdatedRows(
        _ sql: String, bindings: [TypedValue], table: String,
        columns: [ColumnDeclaration], keyColumn: String, primaryKey: [String], logger: Logger
    ) async throws -> (count: Int, changes: [TableChange]) {
        var count = 0
        var changes: [TableChange] = []
        let integerKey = RowKeyDerivation.isIntegerKey(primaryKey: primaryKey, columns: columns)
        for try await row in try await executeParameterized(sql, bindings: bindings, logger: logger) {
            count += 1
            guard let value = try returnedKeyValue(
                row.makeRandomAccess()[keyColumn], integerKey: integerKey, table: table, column: keyColumn),
                let key = PostgreSQLRowKey.returned(primaryKey: primaryKey, columns: columns, value: value)
            else { continue }
            var values = try? decodeRow(row, columns: columns, table: table)
            if !columns.contains(where: { $0.name == keyColumn }) {
                values?[keyColumn] = value
            }
            changes.append(TableChange(table: table, event: .update, rowKey: key, values: values))
        }
        return (count, changes)
    }

    package func executeDrained(_ sql: String, bindings: [TypedValue], logger: Logger) async throws {
        for try await _ in try await executeParameterized(sql, bindings: bindings, logger: logger) {}
    }
}

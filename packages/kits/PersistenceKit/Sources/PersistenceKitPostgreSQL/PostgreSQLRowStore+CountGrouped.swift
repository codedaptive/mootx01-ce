import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func countGrouped(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) async throws -> [RowGroupCount] {
        let schema = await backend.schemaDeclaration
        try validateGroupColumn(
            table: table, groupBy: groupBy,
            declaration: schema?.tables.first { $0.name == table })
        try refuseProtectedGroupColumn(table: table, column: groupBy.column, config: backend.encryptionConfig)
        let column = SQLQuoting.identifier(groupBy.column)
        let key: String
        switch groupBy {
        case .column: key = column
        case .asciiLowercased:
            key = "translate(\(column), '\(PostgreSQLPredicateCompiler.likeUpper)', '\(PostgreSQLPredicateCompiler.likeLower)')"
        }
        var sql = "SELECT (\(key)) COLLATE \"C\" AS \"k\", COUNT(*) AS \"c\" FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let predicate {
            sql += " WHERE \(try Self.rowWhereSQL(predicate, schema: schema, table: table, startIndex: 1, bindings: &bindings))"
        }
        sql += " GROUP BY 1 ORDER BY 1 NULLS FIRST"
        let _sql = sql
        let _bindings = bindings
        return try await withConnection { conn in
            let pgRows = try await conn.executeParameterized(
                _sql, bindings: _bindings, logger: Logger(label: "pg.row.countGrouped"))
            var groups: [RowGroupCount] = []
            for try await row in pgRows {
                let cells = row.makeRandomAccess()
                var groupKey: String?
                if case .text(let text) = try decodeCell(cells["k"], type: .text, table: table, column: groupBy.column) {
                    groupKey = text
                }
                groups.append(RowGroupCount(
                    key: groupKey, count: Int(try decodeCount(cells["c"], table: table, column: "COUNT(*)"))))
            }
            return groups
        }
    }
}

import Foundation
import PersistenceKit

extension SQLiteBackend {
    func queryRows(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) throws -> [StorageRow] {
        try validateSQLIdentifier(table)
        let schema = tableDeclarations[table]?.table
        try validateProjectedColumns(
            table: table, columns: columns ?? [],
            declared: schema?.projectableColumnNames)
        try validateTextPredicate(table: table, predicate: predicate)
        return try selectRows(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            schema: schema, columns: columns)
    }
}

import Foundation
import PersistenceKit

extension SQLiteBackend {
    func queryDatasetRows(
        table tableName: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) throws -> [StorageRow] {
        if let columns, !columns.isEmpty {
            try validateProjectedColumns(
                table: tableName,
                columns: columns,
                declared: try catalogColumnTypes(tableName).map { Set($0.keys) }
            )
        }
        try validateDatasetTextPredicate(table: tableName, predicate: predicate)
        return try selectRows(
            table: tableName, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            schema: nil, columns: columns)
    }
}

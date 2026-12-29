import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func countGroupedRows(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) throws -> [RowGroupCount] {
        try validateGroupColumn(table: table, groupBy: groupBy, declaration: tableDeclarations[table]?.table)
        try validateTextPredicate(table: table, predicate: predicate)
        try refuseProtectedGroupColumn(table: table, column: groupBy.column, config: encryptionConfig)
        let column = SQLQuoting.identifier(groupBy.column)
        let key: String
        switch groupBy {
        case .column: key = "\(column) COLLATE BINARY"
        case .asciiLowercased: key = "lower(\(column))"
        }
        var sql = "SELECT \(key) AS \"k\", COUNT(*) FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let predicate {
            let compiled = try SQLitePredicateCompiler.compile(predicate)
            sql += " WHERE \(compiled.sql)"
            bindings = compiled.bindings
        }
        sql += " GROUP BY 1 ORDER BY 1 NULLS FIRST"
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }
        var groups: [RowGroupCount] = []
        while try stmt.step() {
            groups.append(RowGroupCount(key: stmt.columnText(0), count: Int(stmt.columnInt64(1))))
        }
        return groups
    }
}

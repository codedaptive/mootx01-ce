import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func selectRows(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        schema: TableDeclaration?,
        columns: [String]?
    ) throws -> [StorageRow] {
        let injectedKeyID = rowCryptoProjectionNeedsKeyID(
            table: table, columns: columns, config: encryptionConfig)
        let projection: String
        if let columns, !columns.isEmpty {
            let selected = injectedKeyID ? columns + [rowCryptoKeyIDColumn] : columns
            projection = selected.map { "\"\($0)\"" }.joined(separator: ", ")
        } else {
            projection = "*"
        }
        var sql = "SELECT \(projection) FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let predicate {
            let compiled = try SQLitePredicateCompiler.compile(predicate)
            sql += " WHERE \(compiled.sql)"
            bindings = compiled.bindings
        }
        if !orderBy.isEmpty {
            let parts = try orderBy.map { clause -> String in
                try validateSQLIdentifier(clause.column.name)
                let dir = clause.direction == .ascending ? "ASC" : "DESC"
                return "\"\(clause.column.name)\" \(dir)"
            }
            sql += " ORDER BY " + parts.joined(separator: ", ")
        }
        if let limit { sql += " LIMIT \(limit)" }
        if let offset, offset > 0 { sql += " OFFSET \(offset)" }

        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }

        var rows: [StorageRow] = []
        while try stmt.step() {
            var values: [String: TypedValue] = [:]
            for i in 0..<stmt.columnCount() {
                let name = stmt.columnName(i)
                values[name] = try readColumn(stmt: stmt, index: i, schema: schema, columnName: name, table: table)
            }
            var decoded = try decryptedForRead(values, table: table, config: encryptionConfig)
            if injectedKeyID { decoded[rowCryptoKeyIDColumn] = nil }
            rows.append(StorageRow(values: decoded))
        }
        return rows
    }
}

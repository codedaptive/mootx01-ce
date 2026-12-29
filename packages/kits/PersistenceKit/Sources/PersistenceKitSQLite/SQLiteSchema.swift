// SQLiteSchema.swift
//
// Translates PersistenceKit SchemaDeclaration types into SQLite DDL.
// The migrations bookkeeping table's DDL is in SQLiteSchema+InternalTables.swift.

import Foundation
import PersistenceKit

package enum SQLiteSchema {

    /// Map PersistenceKit ColumnType to SQLite native type.
    static func nativeType(_ type: ColumnType) -> String {
        switch type {
        case .uuid:        return "TEXT"        // UUID stored as canonical string
        case .bitmap:      return "INTEGER"
        case .text:        return "TEXT"
        case .timestamp:   return "TEXT"        // ISO-8601 UTC
        case .float:       return "REAL"
        case .int:         return "INTEGER"
        case .bool:        return "INTEGER"     // 0/1
        case .blob:        return "BLOB"
        case .json:        return "BLOB"
        case .hlc:         return "INTEGER"     // packed UInt64 as signed
        case .fingerprint: return "BLOB"        // 32 bytes
        }
    }

    /// Emit CREATE TABLE statement.
    static func createTable(_ decl: TableDeclaration) -> String {
        var parts: [String] = []
        for col in decl.columns {
            var line = "\(SQLQuoting.identifier(col.name)) \(nativeType(col.type))"
            if !col.nullable { line += " NOT NULL" }
            if let dv = col.defaultValue {
                line += " DEFAULT \(literalSQL(dv))"
            }
            parts.append(line)
        }
        // Generated columns. Always STORED for cross-backend parity
        // with PostgreSQL (which has no VIRTUAL form). Indexable by
        // an ordinary CREATE INDEX naming the column.
        for gen in decl.generatedColumns {
            let line = "\(SQLQuoting.identifier(gen.name)) \(nativeType(gen.type)) "
                + "GENERATED ALWAYS AS (\(gen.expression.renderSQL())) STORED"
            parts.append(line)
        }
        if !decl.primaryKey.isEmpty {
            let cols = decl.primaryKey.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
            parts.append("PRIMARY KEY (\(cols))")
        }
        for unique in decl.uniqueConstraints {
            let cols = unique.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
            parts.append("UNIQUE (\(cols))")
        }
        return "CREATE TABLE IF NOT EXISTS \(SQLQuoting.identifier(decl.name)) (\n  " + parts.joined(separator: ",\n  ") + "\n)"
    }

    /// `CREATE [UNIQUE] INDEX IF NOT EXISTS`, with a `WHERE` clause for a
    /// partial index (`IndexDeclaration.predicateSQL()`).
    static func createIndex(_ decl: IndexDeclaration) throws -> String {
        let unique = decl.unique ? "UNIQUE " : ""
        let cols = decl.columns.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
        let partial = try decl.predicateSQL().map { " WHERE \($0)" } ?? ""
        return "CREATE \(unique)INDEX IF NOT EXISTS \(SQLQuoting.identifier(decl.name)) ON \(SQLQuoting.identifier(decl.table)) (\(cols))\(partial)"
    }

    /// Emit the BEFORE UPDATE / BEFORE DELETE trigger pair that
    /// makes a table append-only. Each trigger aborts the statement
    /// with a descriptive message. Returns an empty array for
    /// tables that are not append-only.
    static func appendOnlyTriggers(_ decl: TableDeclaration) -> [String] {
        guard decl.appendOnly else { return [] }
        let t = decl.name
        let updateTrigger = """
        CREATE TRIGGER IF NOT EXISTS \(SQLQuoting.identifier("trg_\(t)_no_update"))
        BEFORE UPDATE ON \(SQLQuoting.identifier(t))
        BEGIN SELECT RAISE(ABORT, \(SQLQuoting.stringLiteral("table \(t) is append-only"))); END
        """
        let deleteTrigger = """
        CREATE TRIGGER IF NOT EXISTS \(SQLQuoting.identifier("trg_\(t)_no_delete"))
        BEFORE DELETE ON \(SQLQuoting.identifier(t))
        BEGIN SELECT RAISE(ABORT, \(SQLQuoting.stringLiteral("table \(t) is append-only"))); END
        """
        return [updateTrigger, deleteTrigger]
    }

    /// Render a TypedValue as a SQLite literal (for DEFAULT clauses).
    /// Only handles trivial cases; complex defaults use NULL.
    static func literalSQL(_ v: TypedValue) -> String {
        switch v {
        case .null: return "NULL"
        case .bool(let b): return b ? "1" : "0"
        case .int(let i): return String(i)
        case .bitmap(let i): return String(i)
        case .float(let d): return String(d)
        case .text(let s): return SQLQuoting.stringLiteral(s)
        case .uuid(let u): return "'\(u.uuidString)'"
        case .timestamp(let d): return "'\(ISO8601.string(from: d))'"
        case .hlc(let h): return String(Int64(bitPattern: h.packed))
        default: return "NULL"
        }
    }
}

// PostgreSQLSchemaEmitter.swift
//
// Schema declaration → PostgreSQL DDL emission.

import Foundation
import PersistenceKit

enum PostgreSQLSchemaEmitter {

    static func createTableSQL(_ table: TableDeclaration) -> String {
        var cols: [String] = []
        for c in table.columns {
            cols.append(columnSQL(c))
        }
        // Generated columns. PostgreSQL only supports STORED, which
        // matches the cross-backend contract.
        for gen in table.generatedColumns {
            // renderSQL emits an integer expression (booleans as 0/1, shared
            // with InMemory/SQLite). A .bool generated column maps to PG
            // BOOLEAN, which won't accept an integer default — cast it.
            let expr = gen.type == .bool
                ? "(\(gen.expression.renderSQL()))::boolean"
                : gen.expression.renderSQL()
            cols.append("\(SQLQuoting.identifier(gen.name)) \(typeSQL(gen.type)) "
                + "GENERATED ALWAYS AS (\(expr)) STORED")
        }
        if !table.primaryKey.isEmpty {
            let pk = table.primaryKey.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
            cols.append("PRIMARY KEY (\(pk))")
        }
        for uc in table.uniqueConstraints {
            let cs = uc.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
            cols.append("UNIQUE (\(cs))")
        }
        return "CREATE TABLE IF NOT EXISTS \(SQLQuoting.identifier(table.name)) (\n  " + cols.joined(separator: ",\n  ") + "\n)"
    }

    static func columnSQL(_ c: ColumnDeclaration) -> String {
        var parts: [String] = [SQLQuoting.identifier(c.name), typeSQL(c.type)]
        if !c.nullable { parts.append("NOT NULL") }
        if let dv = c.defaultValue {
            parts.append("DEFAULT \(literalSQL(dv))")
        }
        return parts.joined(separator: " ")
    }

    static func typeSQL(_ t: ColumnType) -> String {
        switch t {
        case .uuid: return "UUID"
        case .bitmap, .int: return "BIGINT"
        case .text: return "TEXT"
        case .timestamp: return "TIMESTAMPTZ"
        case .float: return "DOUBLE PRECISION"
        case .bool: return "BOOLEAN"
        case .blob: return "BYTEA"
        case .json: return "JSONB"
        case .hlc: return "BIGINT"  // packed
        case .fingerprint: return "BYTEA"
        }
    }

    /// The name PostgreSQL's `format_type(atttypid, atttypmod)` reports for a column
    /// that `typeSQL(t)` created. `typeSQL` writes the DDL spelling (`TIMESTAMPTZ`);
    /// the catalog spells the same type out (`timestamp with time zone`), and a
    /// read-only registration compares against what the catalog holds. One case per
    /// `typeSQL` case, so a new `ColumnType` fails to compile here until it is mapped.
    static func catalogTypeName(_ t: ColumnType) -> String {
        switch t {
        case .uuid: return "uuid"
        case .bitmap, .int: return "bigint"
        case .text: return "text"
        case .timestamp: return "timestamp with time zone"
        case .float: return "double precision"
        case .bool: return "boolean"
        case .blob: return "bytea"
        case .json: return "jsonb"
        case .hlc: return "bigint"
        case .fingerprint: return "bytea"
        }
    }

    static func literalSQL(_ v: TypedValue) -> String {
        switch v {
        case .null: return "NULL"
        case .bool(let b): return b ? "TRUE" : "FALSE"
        case .int(let i), .bitmap(let i): return String(i)
        case .float(let f): return String(f)
        case .text(let s): return SQLQuoting.stringLiteral(s)
        default: return "NULL"
        }
    }

    /// `CREATE [UNIQUE] INDEX IF NOT EXISTS`, with a `WHERE` clause for a
    /// partial index (`IndexDeclaration.predicateSQL()`). With
    /// `collation: .byteOrder`, each key column that `schema`'s table
    /// `idx.table` declares `.text` (in `columns` or `generatedColumns`) is
    /// written `COLLATE "C"`; other key columns, every key of a table `schema`
    /// does not declare, and the `WHERE` clause are written as without it.
    static func createIndexSQL(_ idx: IndexDeclaration, schema: SchemaDeclaration) throws -> String {
        let unique = idx.unique ? "UNIQUE " : ""
        let textColumns = idx.collation == nil ? [] : declaredTextColumnNames(table: idx.table, in: schema)
        let cols = idx.columns.map { col in
            textColumns.contains(col) ? "\(SQLQuoting.identifier(col)) COLLATE \"C\"" : SQLQuoting.identifier(col)
        }.joined(separator: ", ")
        let partial = try idx.predicateSQL().map { " WHERE \($0)" } ?? ""
        return "CREATE \(unique)INDEX IF NOT EXISTS \(SQLQuoting.identifier(idx.name)) ON \(SQLQuoting.identifier(idx.table)) (\(cols))\(partial)"
    }

    /// The names of the columns and generated columns `schema`'s table `table`
    /// declares `.text`; empty when `schema` does not declare that table.
    private static func declaredTextColumnNames(table: String, in schema: SchemaDeclaration) -> Set<String> {
        guard let decl = schema.tables.first(where: { $0.name == table }) else { return [] }
        let plain = decl.columns.filter { $0.type == .text }.map(\.name)
        let generated = decl.generatedColumns.filter { $0.type == .text }.map(\.name)
        return Set(plain + generated)
    }
}

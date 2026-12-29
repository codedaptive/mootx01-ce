import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    package func createDeclaredTables(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        for table in schema.tables {
            try await conn.executeSimple(PostgreSQLSchemaEmitter.createTableSQL(table), logger: logger)
            for stmt in PostgreSQLSchemaEmitter.appendOnlyTriggerStatements(table) {
                try await conn.executeSimple(stmt, logger: logger)
            }
        }
    }

    package func recordKitVersion(_ version: Int, kitID: String, connection conn: PostgresConnection) async throws {
        try await writeSchemaVersion(version, kitID: kitID, connection: conn)
        if try await readSchemaVersion(connection: conn) < version {
            try await writeSchemaVersion(version, key: "schema_version", connection: conn)
        }
    }

    package func createDeclaredIndices(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        for idx in schema.indices {
            try await conn.executeSimple(try PostgreSQLSchemaEmitter.createIndexSQL(idx, schema: schema), logger: logger)
        }
    }
}

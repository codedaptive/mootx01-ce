import PersistenceKit
import PersistenceKitPostgreSQL
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    func runLadder(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        if try await hasNoTables(connection: conn) { return try await openSchema(schema, connection: conn) }
        try await refuseNonPersistenceKitStore(connection: conn)
        try await requireCurrentStorageLayout(connection: conn)
        try await runLadder(schema, connection: conn, withinLayout: false)
    }

    func runLadder(_ schema: SchemaDeclaration, connection conn: PostgresConnection, withinLayout: Bool) async throws {
        let stored = try await ledgerVersion(kitID: schema.kitID, connection: conn)
        if !withinLayout {
            guard let stored else { return try await openSchema(schema, connection: conn) }
            try schema.refuseKitVersionConflict(stored: stored, declaredTablePresent: false)
        }
        let current = stored ?? 0
        let pending = try schema.pendingMigrations(atStoredVersion: current)
        var committedTables = schemaDeclaration?.tables ?? []
        for (index, m) in pending.enumerated() {
            committedTables = try await runHop(
                m, seeding: index == 0, schema: schema, committed: committedTables, withinLayout: withinLayout, connection: conn)
            if withinLayout { continue }
            committedTables = foldingTableDeclarations(committedTables, operations: m.operations)
            let registered = schemaDeclaration ?? schema
            schemaDeclaration = SchemaDeclaration(
                kitID: registered.kitID, version: registered.version, tables: committedTables,
                indices: registered.indices, migrations: registered.migrations
            )
        }
        if current < schema.version,
           try await readSchemaVersion(kitID: schema.kitID, connection: conn) < schema.version {
            try await recordKitVersion(schema.version, kitID: schema.kitID, connection: conn)
        }
        guard !withinLayout else { return }
        if !pending.isEmpty { try await createDeclaredIndices(schema, connection: conn) }
        schemaDeclaration = Self.mergedDeclarations(schemaDeclaration, schema)
    }

    private func runHop(
        _ m: Migration, seeding: Bool, schema: SchemaDeclaration, committed: [TableDeclaration],
        withinLayout: Bool, connection conn: PostgresConnection
    ) async throws -> [TableDeclaration] {
        do {
            if withinLayout {
                try await applyHop(m, schema: schema, connection: conn)
                return committed
            }
            var tables = committed
            try await ladderStep(connection: conn) {
                if seeding { tables = try await seedCommittedTables(schema, tables, connection: conn) }
                try await applyHop(m, schema: schema, connection: conn)
            }
            return tables
        } catch let discarded as PostgreSQLDiscardedConnection {
            throw PostgreSQLDiscardedConnection(
                underlying: StorageError.migrationFailed(version: m.toVersion, reason: "\(discarded.underlying)"))
        } catch {
            throw StorageError.migrationFailed(version: m.toVersion, reason: "\(error)")
        }
    }

    private func applyHop(_ m: Migration, schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        for op in m.operations {
            try await applyOperation(op, schema: schema, connection: conn)
        }
        try await recordKitVersion(m.toVersion, kitID: schema.kitID, connection: conn)
    }

    private func seedCommittedTables(
        _ schema: SchemaDeclaration, _ committed: [TableDeclaration], connection conn: PostgresConnection
    ) async throws -> [TableDeclaration] {
        try await createDeclaredTables(schema, connection: conn)
        var seeded = committed
        for table in schema.tables where !seeded.contains(where: { $0.name == table.name }) {
            let rows = try await conn.executeParameterized(
                "SELECT attname::text AS name FROM pg_attribute WHERE attrelid = to_regclass($1) AND attnum > 0 AND NOT attisdropped",
                bindings: [.text(SQLQuoting.identifier(table.name))], logger: logger)
            var present = Set<String>()
            for try await row in rows {
                present.insert(try row.makeRandomAccess()["name"].decode(String.self, context: .default))
            }
            seeded.append(TableDeclaration(
                name: table.name, columns: table.columns.filter { present.contains($0.name) },
                primaryKey: table.primaryKey, uniqueConstraints: table.uniqueConstraints,
                generatedColumns: table.generatedColumns.filter { present.contains($0.name) },
                appendOnly: table.appendOnly, hashable: table.hashable))
        }
        return seeded
    }
}

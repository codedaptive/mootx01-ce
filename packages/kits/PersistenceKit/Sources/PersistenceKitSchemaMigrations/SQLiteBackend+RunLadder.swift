import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {
    func runLadder(_ schema: SchemaDeclaration) throws {
        if try hasNoTables() { return try openSchema(schema) }
        try refuseNonPersistenceKitStore()
        try requireCurrentStorageLayout()
        guard let current = try strictLedgerVersion(kitID: schema.kitID) else {
            return try openSchema(schema)
        }
        try schema.refuseKitVersionConflict(stored: current, declaredTablePresent: false)
        try validateTableDeclarations(from: schema)
        let pending = try schema.pendingMigrations(atStoredVersion: current)

        var committedTables = tableDeclarations.values
            .filter { $0.kitID == schema.kitID }.map(\.table)
            .sorted { $0.name < $1.name }

        if current < schema.version {
            for (index, migration) in pending.enumerated() {
                do {
                    try inOneStepTransaction {
                        if index == 0 {
                            try createDeclaredTables(schema)
                            for table in schema.tables where !committedTables.contains(where: { $0.name == table.name }) {
                                if let registered = tableDeclarations[table.name] {
                                    committedTables.append(registered.table)
                                    continue
                                }
                                let probe = try connection.prepare("PRAGMA table_xinfo(\(SQLQuoting.identifier(table.name)))")
                                defer { probe.finalize() }
                                var present = Set<String>()
                                while try probe.step() {
                                    if let name = probe.columnText(1) { present.insert(name) }
                                }
                                committedTables.append(TableDeclaration(
                                    name: table.name, columns: table.columns.filter { present.contains($0.name) },
                                    primaryKey: table.primaryKey, uniqueConstraints: table.uniqueConstraints,
                                    generatedColumns: table.generatedColumns.filter { present.contains($0.name) },
                                    appendOnly: table.appendOnly, hashable: table.hashable))
                            }
                        }
                        for op in migration.operations {
                            try applyOperation(op, schema: schema)
                        }
                        try recordSchemaVersion(kitID: schema.kitID, version: migration.toVersion)
                    }
                } catch {
                    throw StorageError.migrationFailed(
                        version: migration.toVersion,
                        reason: "\(error)"
                    )
                }
                committedTables = foldingTableDeclarations(committedTables, operations: migration.operations)
                registerTableDeclarations(from: SchemaDeclaration(
                    kitID: schema.kitID, version: migration.toVersion,
                    tables: committedTables, migrations: [migration]
                ), recordTransactionUndo: true)
            }

            let final = try currentSchemaVersion(kitID: schema.kitID)
            if final < schema.version {
                try recordSchemaVersion(kitID: schema.kitID, version: schema.version)
            }
        }
        if !pending.isEmpty { try createDeclaredIndices(schema) }
        registerTableDeclarations(from: schema, recordTransactionUndo: true)
    }
}

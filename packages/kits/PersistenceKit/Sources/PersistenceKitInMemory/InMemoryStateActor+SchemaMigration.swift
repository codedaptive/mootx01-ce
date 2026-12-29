import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func openSchema(_ schema: SchemaDeclaration) async throws {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        try refuseKitConflict(schema)
        if let stored = state.kitSchemaVersions?[schema.kitID] {
            try schema.requireFrozenVersion(stored)
        } else {
            createKit(schema)
        }
        state.schemaDeclaration = schema
    }

    func applyMigrations(_ schema: SchemaDeclaration) async throws {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        try refuseKitConflict(schema)
        if let current = state.kitSchemaVersions?[schema.kitID] {
            if try applyMigrationsInner(schema, kitCurrent: current) { registerDeclaredIndexes(schema) }
        } else {
            createKit(schema)
            state.schemaDeclaration = schema
        }
    }

    private func createKit(_ schema: SchemaDeclaration) {
        ensureLedger()
        for table in schema.tables {
            state.tables[table.name] = InMemoryTable(declaration: table)
        }
        registerDeclaredIndexes(schema)
        state.kitSchemaVersions?[schema.kitID] = schema.version
        state.schemaVersion = max(state.schemaVersion, schema.version)
    }

    private func refuseKitConflict(_ schema: SchemaDeclaration) throws {
        let stored = state.kitSchemaVersions?[schema.kitID]
        try schema.refuseKitVersionConflict(
            stored: stored, declaredTablePresent: stored == nil && schema.tables.contains(where: { hasTable($0.name) }))
    }

    private func registerDeclaredIndexes(_ schema: SchemaDeclaration) {
        for index in schema.indices {
            state.tables[index.table]?.registerIndex(name: index.name, columns: index.columns)
        }
    }

    private func applyMigrationsInner(_ schema: SchemaDeclaration, kitCurrent: Int) throws -> Bool {
        guard kitCurrent < schema.version else { return false }
        if schema.ladderHasHole(atStoredVersion: kitCurrent) {
            throw schema.ladderHoleError(atStoredVersion: kitCurrent)
        }
        let pending = schema.migrations
            .filter { $0.fromVersion >= kitCurrent && $0.toVersion <= schema.version }
            .sorted(by: { $0.fromVersion < $1.fromVersion })
        for (index, migration) in pending.enumerated() {
            let restorePoint = state
            if index == 0 {
                for table in schema.tables where state.tables[table.name] == nil {
                    state.tables[table.name] = InMemoryTable(declaration: table)
                }
            }
            do {
                for op in migration.operations {
                    try applyOperation(op, toVersion: migration.toVersion)
                }
                state.kitSchemaVersions?[schema.kitID] = migration.toVersion
                state.schemaVersion = max(state.schemaVersion, migration.toVersion)
            } catch {
                state = restorePoint
                throw error
            }
        }
        if (state.kitSchemaVersions?[schema.kitID] ?? 0) < schema.version {
            state.kitSchemaVersions?[schema.kitID] = schema.version
            state.schemaVersion = max(state.schemaVersion, schema.version)
        }
        return !pending.isEmpty
    }
}

import PersistenceKit

extension SQLiteStorage {
    public func openAtomically(schema: SchemaDeclaration) async throws {
        try schema.validateTableNames()
        try await transaction(isolation: .readCommitted) { _ in
            let stored = try await self.currentSchemaVersion(for: schema.kitID)
            if stored > schema.version {
                throw StorageError.schemaMismatch(expected: schema.version, actual: stored)
            }
            try await self.open(schema: schema)
        }
    }
}

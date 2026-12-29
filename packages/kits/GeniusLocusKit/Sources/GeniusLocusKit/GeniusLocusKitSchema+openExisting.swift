import PersistenceKit

extension GeniusLocusKitSchema {
    /// Register `schema` on an existing estate's `storage` with
    /// `Storage.openExisting(schema:)`: no DDL and no write. A ledger row that
    /// is missing (stored 0) or below the declaration throws
    /// `EstateFormatError.migrationRequired` with cause `.kitSchema`; every
    /// other error is rethrown unchanged.
    static func openExisting(_ schema: SchemaDeclaration, on storage: any Storage) async throws {
        try await withSchemaRefusalMapping {
            try await storage.openExisting(schema: schema)
        }
    }

    static func withSchemaRefusalMapping(_ open: () async throws -> Void) async throws {
        do {
            try await open()
        } catch let StorageError.frozenSchemaRequiresMigration(kitID, storedVersion, declaredVersion) {
            throw EstateFormatError.migrationRequired(
                current: .current, cause: .kitSchema(kit: kitID, stored: storedVersion, required: declaredVersion))
        }
    }
}

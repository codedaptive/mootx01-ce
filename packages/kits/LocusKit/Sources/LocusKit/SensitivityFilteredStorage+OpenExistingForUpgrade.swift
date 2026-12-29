import PersistenceKit

extension SensitivityFilteredStorage {

    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
}

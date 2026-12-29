import PersistenceKit

extension GeniusLocusKitSchema {
    /// Open the current GLK layout on `storage`. A store without a composite
    /// ledger row opens each component declaration, then the tableless
    /// composite. Existing component tables without their ledger row require
    /// migration. A store that holds the composite row registers the composite, then
    /// each component declaration under its own kit ID, with
    /// `openExisting(_:on:)`: no DDL and no write, and a declaration whose ledger
    /// row is missing or below its declared version is refused with
    /// `EstateFormatError.migrationRequired`.
    package static func openEstateLayout(on storage: any Storage) async throws {
        guard try await storage.currentSchemaVersion(for: kitID) != 0 else {
            return try await withSchemaRefusalMapping {
                for component in componentDeclarations { try await storage.open(schema: component) }
                try await storage.open(schema: estateSchemaDeclaration)
            }
        }
        try await openExisting(estateSchemaDeclaration, on: storage)
        for component in componentDeclarations { try await openExisting(component, on: storage) }
    }
}

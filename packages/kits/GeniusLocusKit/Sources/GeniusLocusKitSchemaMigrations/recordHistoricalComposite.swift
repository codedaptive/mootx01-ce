import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

func recordHistoricalComposite(
    _ frozen: SchemaDeclaration, on storage: any Storage, admission: SchemaUpgradeAdmission?
) async throws {
    let composite = GeniusLocusKitSchema.historicalMigrationDeclaration(frozen)
    guard try await storage.currentSchemaVersion(for: composite.kitID) < composite.version else { return }
    try await migrateSchema(of: storage, to: composite, admission: admission)
}

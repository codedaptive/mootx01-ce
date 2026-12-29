#if GLK_MIGRATION_V1_12_TO_V1_13
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Adds the typed canonical-fact payload table to a 1.12 estate.
/// Existing KGFact triples and P03/P06 rows remain intact; accepted typed
/// values are written by the normal publication path after this schema step.
public enum FactCanonicalValueMigration {
    public enum Error: Swift.Error, Sendable {
        case unsupportedFormat(EstateFormatVersion?)
        case incompleteSchema
    }

    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_13 { return }
        guard found == .v1_12 else { throw Error.unsupportedFormat(found) }

        let canonical = FactCanonicalValueStore.schemaDeclaration
        try await migrateSchema(of: storage, to: canonical, admission: admission)
        try await recordHistoricalComposite(
            GeniusLocusKitSchema.preP14EstateSchemaDeclaration, on: storage, admission: admission)
        guard try await storage.currentSchemaVersion(for: canonical.kitID) >= canonical.version else {
            throw Error.incompleteSchema
        }
        _ = try await storage.rowStore.count(table: "kg_fact_canonical_values", where: nil)
        try await format.stamp(.v1_13, now: now)
    }
}
#endif

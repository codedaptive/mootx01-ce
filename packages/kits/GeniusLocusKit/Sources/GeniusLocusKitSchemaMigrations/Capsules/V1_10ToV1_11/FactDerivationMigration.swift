#if GLK_MIGRATION_V1_10_TO_V1_11
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.10 to 1.11 schema transition. No historical fact rows are bound:
/// pre-protocol facts keep their original visibility and provenance.
public enum FactDerivationMigration {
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
        if found == .v1_11 { return }
        guard found == .v1_10 else { throw Error.unsupportedFormat(found) }

        try await migrateSchema(of: storage, to: DerivationStore.schemaDeclaration, admission: admission)
        try await migrateSchema(of: storage, to: FactDerivationBindingStore.schemaDeclaration, admission: admission)
        try await recordHistoricalComposite(
            GeniusLocusKitSchema.preP06EstateSchemaDeclaration, on: storage, admission: admission)
        guard try await storage.currentSchemaVersion(for: DerivationStore.schemaDeclaration.kitID) >= DerivationStore.schemaDeclaration.version,
              try await storage.currentSchemaVersion(for: FactDerivationBindingStore.schemaDeclaration.kitID) >= FactDerivationBindingStore.schemaDeclaration.version else {
            throw Error.incompleteSchema
        }
        _ = try await storage.rowStore.count(table: "derivation_results", where: nil)
        _ = try await storage.rowStore.count(table: "derivation_result_parts", where: nil)
        _ = try await storage.rowStore.count(table: "derivation_acceptance", where: nil)
        _ = try await storage.rowStore.count(table: "fact_derivation_bindings", where: nil)
        try await format.stamp(.v1_11, now: now)
    }
}
#endif

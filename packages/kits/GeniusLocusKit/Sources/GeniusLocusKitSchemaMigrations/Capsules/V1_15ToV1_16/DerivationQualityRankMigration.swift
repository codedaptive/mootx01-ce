#if GLK_MIGRATION_V1_15_TO_V1_16
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.15→1.16: GeniusLocusKitDerivations schema v2,
/// `derivation_results.quality_rank`. Applies the derivation ladder; the
/// v1 → v2 hop adds the column as NULL on every existing result, and no result
/// is rewritten. Re-stamps the composite schema at the current sum and stamps
/// 1.16 last, so an interrupted run retries the same idempotent steps. The
/// rank of a result an acceptance pointer names is filled by the separate
/// upgrade step `GLKMigrationCatalog.backfillDerivationQualityRanks`.
public enum DerivationQualityRankMigration {
    public enum Error: Swift.Error, Sendable {
        case unsupportedFormat(EstateFormatVersion?)
    }

    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_16 { return }
        guard found == .v1_15 else { throw Error.unsupportedFormat(found) }
        try await migrateSchema(of: storage, to: DerivationStore.schemaDeclaration, admission: admission)
        try await migrateSchema(of: storage, to: GeniusLocusKitSchema.estateSchemaDeclaration, admission: admission)
        try await format.stamp(.v1_16, now: now)
    }
}
#endif

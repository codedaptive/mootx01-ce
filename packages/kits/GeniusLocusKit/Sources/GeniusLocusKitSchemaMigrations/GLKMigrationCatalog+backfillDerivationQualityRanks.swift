import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

public extension GLKMigrationCatalog {
    static func backfillDerivationQualityRanks(
        kit: GeniusLocusKit, handle: EstateHandle, admission: SchemaUpgradeAdmission?
    ) async throws -> DerivationQualityRankBackfillReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        return try await DerivationQualityRankBackfill.run(storage: try await kit.migrationStorage(for: handle))
    }
}

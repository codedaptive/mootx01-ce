#if GLK_MIGRATION_V1_15_TO_V1_16
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runDerivationQualityRankMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await DerivationQualityRankMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

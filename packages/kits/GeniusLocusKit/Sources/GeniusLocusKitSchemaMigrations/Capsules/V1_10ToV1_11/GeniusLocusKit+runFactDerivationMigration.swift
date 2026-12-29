#if GLK_MIGRATION_V1_10_TO_V1_11
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runFactDerivationMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await FactDerivationMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

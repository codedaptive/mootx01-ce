#if GLK_MIGRATION_V1_13_TO_V1_14
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runDerivationCoordinationMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await DerivationCoordinationMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

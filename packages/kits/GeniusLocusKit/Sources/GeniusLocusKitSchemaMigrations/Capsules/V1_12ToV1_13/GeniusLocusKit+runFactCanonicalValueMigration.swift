#if GLK_MIGRATION_V1_12_TO_V1_13
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runFactCanonicalValueMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await FactCanonicalValueMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

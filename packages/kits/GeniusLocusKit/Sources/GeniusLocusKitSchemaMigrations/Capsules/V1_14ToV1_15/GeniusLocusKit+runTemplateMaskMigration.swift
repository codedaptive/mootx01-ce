#if GLK_MIGRATION_V1_14_TO_V1_15
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runTemplateMaskMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await TemplateMaskMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

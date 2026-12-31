#if GLK_MIGRATION_V1_16_TO_V1_17
import Foundation
import GeniusLocusKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    @discardableResult
    func runGrantWireFormMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> GrantWireFormMigration.Report {
        try await GrantWireFormMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

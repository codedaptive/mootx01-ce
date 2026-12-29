#if GLK_MIGRATION_V1_17_TO_V1_18
import Foundation
import CorpusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    @discardableResult
    func runTombstoneSharedRowsMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> TombstoneSharedRowsMigration.Report {
        try await TombstoneSharedRowsMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

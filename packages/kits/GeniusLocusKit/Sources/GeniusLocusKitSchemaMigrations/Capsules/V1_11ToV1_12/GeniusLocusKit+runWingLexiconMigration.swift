#if GLK_MIGRATION_V1_11_TO_V1_12
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    func runWingLexiconMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        try await WingLexiconMigration.run(
            storage: try migrationStorage(for: handle), admission: admission, now: now)
    }
}
#endif

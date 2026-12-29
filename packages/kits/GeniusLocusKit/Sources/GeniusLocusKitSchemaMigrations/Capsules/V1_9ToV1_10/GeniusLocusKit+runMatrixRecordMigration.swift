#if GLK_MIGRATION_V1_9_TO_V1_10
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

package extension GeniusLocusKit {
    @discardableResult
    func runMatrixRecordMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> Bool {
        let storage = try migrationStorage(for: handle)
        return try await MatrixRecordMigration.run(
            storage: storage, estateID: handle.estateUUID, admission: admission, now: now)
    }
}
#endif

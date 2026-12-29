#if GLK_MIGRATION_V1_16_TO_V1_17
import Foundation
import GeniusLocusKit
import PersistenceKit

package extension GeniusLocusKit {
    @discardableResult
    func runGrantWireFormMigration(handle: EstateHandle, now: Date) async throws -> GrantWireFormMigration.Report {
        try await GrantWireFormMigration.run(storage: try migrationStorage(for: handle), now: now)
    }
}
#endif

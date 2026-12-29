#if GLK_MIGRATION_V1_18_TO_V1_19
import Foundation
import GeniusLocusKit
import PersistenceKit

package extension GeniusLocusKit {
    @discardableResult
    func runPostureDeclarationStampMigration(handle: EstateHandle, now: Date) async throws -> PostureDeclarationStampMigration.Report {
        try await PostureDeclarationStampMigration.run(storage: try migrationStorage(for: handle), now: now)
    }
}
#endif

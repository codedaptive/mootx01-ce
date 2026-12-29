import Foundation
import GeniusLocusKit

extension GLKMigrationCatalog {
    public static func prepare(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws -> GLKMigrationPreparation {
        let storage = try await kit.migrationStorage(for: handle)
        _ = try await admit(storage: storage, offlineUpgrade: false)
        try await GeniusLocusKitSchema.attachRecordedSourceStoreDeclarations(on: storage)
        return GLKMigrationPreparation(format: .current, migrated: false, migrationState: nil)
    }
}

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension CommunityEstateHost {

    func prepareExisting(handle: EstateHandle, now: Date) async throws -> GLKMigrationPreparation {
        do {
            return try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        } catch let GLKMigrationCatalogError.migrationRequired(cause) {
            guard case let .formatStamp(stored, _) = cause else {
                throw CommunityEstateUpgradeRequired(found: nil, refusal: .migrationRequired(cause: cause))
            }
            throw CommunityEstateUpgradeRequired(found: stored, refusal: .migrationRequired(cause: cause))
        }
    }
}

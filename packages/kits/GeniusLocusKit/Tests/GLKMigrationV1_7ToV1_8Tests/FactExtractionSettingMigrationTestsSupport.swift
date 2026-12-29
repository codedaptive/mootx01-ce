#if GLK_MIGRATION_V1_7_TO_V1_8

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// Shared setup for the FactExtractionSettingMigrationTests files: the owner, the instant and the
// estate maker.

let testOwner = OwnerCredentials(ownerIdentifier: "test-owner-mig18")
let testNow = Date(timeIntervalSince1970: 1_790_000_000)

func makeEstate(
    stampedAt stamp: EstateFormatVersion? = .v1_7
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, storage: any Storage) {
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: testNow)
    if let stamp {
        try await EstateFormatStore(storage: storage).stamp(stamp, now: testNow)
    }
    let kit = GeniusLocusKit()
    let handle = try await kit.open(
        storage: storage, owner: testOwner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)
    return (kit, handle, storage)
}

#endif

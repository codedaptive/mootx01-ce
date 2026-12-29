import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

let geoTestOwner = OwnerCredentials(ownerIdentifier: "geo-normalization-test")
/// The fixed time the fixtures stamp their estates at.
let geoFixtureNow = Date(timeIntervalSince1970: 1_755_000_000)

func makeGeometryEstate(
    at url: URL,
    rowCount: Int = 5
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, storage: SQLiteStorage) {
    try await makeRawReserveEstate(at: url, rowCount: rowCount, owner: geoTestOwner, now: geoFixtureNow)
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    try await EstateFormatStore(storage: storage).stamp(.current, now: geoFixtureNow)
    let kit = GeniusLocusKit()
    // InMemoryEstateIdentityKeyStore: keeps the Ed25519 signing key out of the Keychain
    // for temp-dir estates (prevents orphan Keychain entries on test-loop teardown).
    let handle = try await kit.open(
        storage: storage,
        owner: geoTestOwner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: geoFixtureNow)
    return (kit, handle, storage)
}

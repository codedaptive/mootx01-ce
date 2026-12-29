import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

/// Estate setup shared by the ExchangeAdapter unit tests
/// (`ExchangeAdapterTests`) and disk tests (`ExchangeAdapterDiskTests`).
/// Fixture paths are not here: the test runner prefix-maps `#filePath` in
/// library targets such as this one to `/^src/...`, so each test file
/// resolves the fixtures from its own `#filePath`.
public enum ExchangeAdapterTestSupport {

    /// Open one estate through GeniusLocusKit over in-memory storage.
    public static func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "exchange-adapter-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }
}

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct EstateEntryNowTests {
    @Test(arguments: ["created_at", "last_modified"])
    func createStampsManifest(key: String) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"),
            now: Date(timeIntervalSince1970: 1_700_000_000.5))
        let store = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        #expect(try await store.getMeta(key: key) == "2023-11-14T22:13:20.500Z")
    }

    @Test(arguments: ["created_at", "last_modified"])
    func openFreshStampsManifest(key: String) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await Estate.open(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Date(timeIntervalSince1970: 1_800_000_000))
        let store = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await store.getMeta(key: key) == "2027-01-15T08:00:00.000Z")
    }

    @Test func openFreshSeedsClockFromNow() async throws {
        let estate = try await Estate.open(
            storage: TestStorage.sqlite(TestStorage.tempURL()),
            owner: OwnerCredentials(ownerIdentifier: "owner"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Date(timeIntervalSince1970: 1_800_000_000))
        let clock = await estate.store.hlc
        #expect(try clock.stamp(now: 0).physicalTime == 1_800_000_000_000)
    }

    @Test func openFrozenSeedsClockFromNow() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let owner = OwnerCredentials(ownerIdentifier: "owner")
        _ = try await Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        let fingerprints = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await Estate.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            frozen: true, fingerprintStorage: fingerprints,
            now: Date(timeIntervalSince1970: 1_800_000_000))
        let clock = await estate.store.hlc
        #expect(try clock.stamp(now: 0).physicalTime == 1_800_000_000_000)
    }

    @Test(arguments: ["created_at", "last_modified"])
    func openExistingPreservesManifest(key: String) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let owner = OwnerCredentials(ownerIdentifier: "owner")
        _ = try await Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        let store = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        _ = try await Estate.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await store.getMeta(key: key) == "2023-11-14T22:13:20.500Z")
    }

    @Test(arguments: ["created_at", "last_modified"])
    func openFrozenPreservesManifest(key: String) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let owner = OwnerCredentials(ownerIdentifier: "owner")
        _ = try await Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        let store = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_700_000_000.5))
        let fingerprints = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await Estate.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            frozen: true, fingerprintStorage: fingerprints,
            now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await store.getMeta(key: key) == "2023-11-14T22:13:20.500Z")
    }
}

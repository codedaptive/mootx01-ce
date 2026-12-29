import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - Exclusive-store races

    @Test("a refused identity store adopts the key reloaded after the race")
    func raceRefusedStoreAdoptsReloadedKey() async throws {
        let storage = makeStorage()
        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let stored = try Curve25519.Signing.PrivateKey(
            rawRepresentation: Data(repeating: 0x52, count: 32)
        )
        let keyStore = RaceRefusingIdentityKeyStore(reloadKey: stored.rawRepresentation)

        let estate = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await estate.close() } }

        #expect(keyStore.loadCount == 2, "the refused store must reload the winning key")
        #expect(keyStore.storeCount == 1, "the candidate must be offered to the exclusive store once")
        let manifestPublic = try await estate.manifest.ed25519PublicKey
        #expect(
            manifestPublic == stored.publicKey.rawRepresentation,
            "the manifest must publish the reloaded key, not the discarded candidate"
        )
        let signing = try await estate.signingKey()
        #expect(
            signing.rawRepresentation == stored.rawRepresentation,
            "signing must use the reloaded key, not the discarded candidate"
        )
    }

    @Test("a refused identity store with no reloaded key fails before publishing a public key")
    func raceRefusedStoreWithAbsentReloadFailsOpen() async throws {
        let storage = makeStorage()
        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID
        let keyStore = RaceRefusingIdentityKeyStore(reloadKey: nil)

        let failure = await thrownError {
            try await Estate.open(
                storage: storage,
                owner: testOwner,
                identityKeyStore: keyStore,
                federate: true,
                now: TestInstant.now
            )
        }
        #expect(
            (failure as? EstateError) == .identityKeyUnavailable(estateID: estateID, reason: .absent),
            "an absent reload must fail the open with identityKeyUnavailable(.absent)"
        )
        #expect(keyStore.loadCount == 2, "the refused store must attempt to reload the key")
        #expect(keyStore.storeCount == 1, "an absent reload must not retry storing the candidate")

        let unopened = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: false,
            now: TestInstant.now
        )
        defer { Task { try? await unopened.close() } }
        let manifestPublic = try await unopened.manifest.ed25519PublicKey
        #expect(manifestPublic == nil, "an absent reload must leave ed25519_public_key unwritten")
    }
}

/// Scripts a store race: the first load is absent, the exclusive store refuses,
/// and later loads return the winning key (or remain absent).
private final class RaceRefusingIdentityKeyStore: EstateIdentityKeyStore, @unchecked Sendable {

    private let reloadKey: Data?
    private let lock = NSLock()
    private var loads = 0
    private var stores = 0

    init(reloadKey: Data?) {
        self.reloadKey = reloadKey
    }

    var loadCount: Int {
        lock.withLock { loads }
    }

    var storeCount: Int {
        lock.withLock { stores }
    }

    func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
        lock.withLock {
            loads += 1
            return loads == 1 ? nil : reloadKey
        }
    }

    func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
        lock.withLock { stores += 1 }
        throw EstateError.identityKeyExists(estateID: estateID)
    }

    func deletePrivateKey(forEstateID estateID: UUID) throws {
        Issue.record("an identity store race must not delete a key")
    }
}

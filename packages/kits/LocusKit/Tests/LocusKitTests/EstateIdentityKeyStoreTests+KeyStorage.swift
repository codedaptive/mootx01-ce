import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityKeyStoreTests {
    // MARK: - 1. Private key absent from estate_meta after open

    /// After the Keychain migration, `Estate.open` must not write the private
    /// signing key to the manifest. Any value in `ed25519_private_key_wrapped`
    /// is plaintext-visible to database and backup readers — storing it there
    /// is the security posture the migration is designed to eliminate.
    @Test("Estate.open does not persist the private key in estate_meta")
    func openDoesNotPersistPrivateKeyInMeta() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estate = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await estate.close() } }

        // Read the manifest directly and assert the private key row is absent.
        let manifest = try await estate.manifest
        #expect(
            manifest.ed25519PrivateKeyWrapped == nil,
            "ed25519_private_key_wrapped must not be present in the manifest after Keychain migration"
        )
    }

    // MARK: - 2. Private key present in the identity key store after open

    /// The private key must be stored in the injected key store (not in
    /// `estate_meta`) so grant signing works. The in-memory store is
    /// inspectable after the estate is opened, letting us verify that the
    /// key was stored in the right place.
    @Test("Estate.open stores the private key in the identity key store")
    func openStoresPrivateKeyInKeyStore() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estate = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let estateID = await estate.estateUUID
        defer { Task { try? await estate.close() } }

        // The key store should contain the private key for this estate UUID.
        let storedKey = keyStore._storedPrivateKey(forEstateID: estateID)
        #expect(storedKey != nil, "private key must be present in the key store after open")
        #expect(storedKey?.count == 32, "Curve25519 private key is always 32 bytes")
    }
}

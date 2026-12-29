import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityKeyStoreTests {
    // MARK: - 5. Key stability across reopen

    /// Re-opening an estate that already has an `ed25519_public_key` in its
    /// manifest does NOT regenerate the keypair. The same public key is present
    /// on the second open, and the key store retains the original private key.
    @Test("Re-opening an estate does not regenerate the Ed25519 keypair")
    func reopenDoesNotRegenerateKeypair() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        // First open: generates the keypair.
        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let first = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let pubKeyFirst = try await first.manifest.ed25519PublicKey
        let rawFirst = try await first.signingKey().rawRepresentation
        try await first.close()

        // Second open: loads from the key store; must NOT regenerate.
        let second = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await second.close() } }

        let pubKeySecond = try await second.manifest.ed25519PublicKey
        let rawSecond = try await second.signingKey().rawRepresentation

        #expect(pubKeyFirst == pubKeySecond, "public key must be stable across reopens")
        #expect(rawFirst == rawSecond, "private key bytes must be stable across reopens")
        #expect(
            try await second.manifest.ed25519PrivateKeyWrapped == nil,
            "ed25519_private_key_wrapped must remain absent across reopens"
        )
    }

    // MARK: - 6. signingKey throws when key store has no key

    /// A fresh store on a subsequent open does not contain the private key.
    /// The estate opens successfully, but `signingKey()` throws `.absent`.
    @Test("signingKey throws absent when key store does not contain the key")
    func signingKeyThrowsWhenKeyStoreEmpty() async throws {
        let storage = makeStorage()
        let firstKeyStore = InMemoryEstateIdentityKeyStore()

        // First open: generates the keypair, stores in firstKeyStore.
        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let first = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: firstKeyStore,
            federate: true,
            now: TestInstant.now
        )
        try await first.close()

        // Second open: uses a fresh (empty) key store — simulates a Keychain
        // wipe or a key store that was not seeded.
        let emptyStore = InMemoryEstateIdentityKeyStore()
        let second = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: emptyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await second.close() } }

        let estateID = await second.estateUUID
        await #expect(throws: EstateError.identityKeyUnavailable(estateID: estateID, reason: .absent)) {
            try await second.signingKey()
        }
    }
}

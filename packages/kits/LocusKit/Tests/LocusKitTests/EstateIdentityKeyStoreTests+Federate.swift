import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityKeyStoreTests {
    // MARK: - 7. federate:false skips the identity step entirely

    /// A non-federating open (`federate: false`, the default) skips the whole
    /// identity-establishment step:
    /// no keypair is minted, nothing is written to the identity key store, no
    /// public key lands in the manifest, and no in-memory signing key exists.
    @Test("federate:false mints nothing and touches no key store")
    func federateFalseSkipsIdentityMint() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estate = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: false,
            now: TestInstant.now
        )
        let estateID = await estate.estateUUID
        defer { Task { try? await estate.close() } }

        #expect(
            try await estate.manifest.ed25519PublicKey == nil,
            "non-federating open must not write a public key to the manifest"
        )
        #expect(
            keyStore._storedPrivateKey(forEstateID: estateID) == nil,
            "non-federating open must not store a private key"
        )
        await #expect(throws: EstateError.identityKeyUnavailable(estateID: estateID, reason: .notFederating)) {
            try await estate.signingKey()
        }
    }

    // MARK: - 8. federate is per-open, not a persistent estate property

    /// An estate first opened with `federate: false` and later reopened with
    /// `federate: true` mints then; the declaration governs only the open it is
    /// passed to.
    @Test("federating reopen after a federate:false open mints the identity")
    func federatingReopenMintsAfterNonFederatingOpen() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        _ = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let first = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: false,
            now: TestInstant.now
        )
        try await first.close()

        let second = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await second.close() } }

        #expect(
            try await second.manifest.ed25519PublicKey != nil,
            "federating reopen must mint the identity"
        )
        #expect(
            try await second.signingKey().rawRepresentation.count == 32,
            "federating reopen must cache the freshly-minted signing key"
        )
    }
}

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 1. Adoption of a key already in the store

    /// A key already stored for the estate, with no public key in the manifest,
    /// is adopted on the first federating open: its public half is written to the
    /// manifest, the stored bytes are unchanged, and signing uses it. Nothing is
    /// minted over it.
    @Test("first federating open adopts the key already in the store")
    func firstFederatingOpenAdoptsExistingStoredKey() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID
        let stored = Curve25519.Signing.PrivateKey()
        try keyStore.storePrivateKey(stored.rawRepresentation, forEstateID: estateID)

        let estate = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await estate.close() } }

        let manifestPublic = try await estate.manifest.ed25519PublicKey
        #expect(
            manifestPublic == stored.publicKey.rawRepresentation,
            "the manifest public key must be the public half of the adopted key"
        )
        #expect(
            keyStore._storedPrivateKey(forEstateID: estateID) == stored.rawRepresentation,
            "adoption must leave the stored key bytes unchanged"
        )
        let signing = try await estate.signingKey()
        #expect(
            signing.rawRepresentation == stored.rawRepresentation,
            "signing must use the adopted key"
        )
    }
}

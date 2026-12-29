import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 4. A deleted key is never re-minted

    /// After the stored key is deleted, a federating reopen still opens. It does
    /// not mint into the store, and the manifest public key is unchanged. Signing
    /// throws `.absent`.
    @Test("a deleted identity key is never re-minted and signing throws absent")
    func deletedKeyNeverRemintsAndSigningThrows() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID
        let first = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let mintedPublicBefore = try await first.manifest.ed25519PublicKey
        let minted = try #require(mintedPublicBefore)
        try keyStore.deletePrivateKey(forEstateID: estateID)

        let reopened = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await reopened.close() } }

        #expect(
            keyStore._storedPrivateKey(forEstateID: estateID) == nil,
            "a federating reopen must not re-mint a key into the store"
        )
        let reopenedPublic = try await reopened.manifest.ed25519PublicKey
        #expect(
            reopenedPublic == minted,
            "the manifest public key must be unchanged by the reopen"
        )

        let thrown = await thrownError { try await reopened.signingKey() }
        let typed = thrown as? EstateError
        #expect(
            typed == .identityKeyUnavailable(estateID: estateID, reason: .absent),
            "signing must throw .absent when the stored key is gone"
        )
        #expect(
            String(describing: thrown) == "estate \(hyphenatedText(estateID)) has no identity key in its key store",
            "the absent description text must match the contract"
        )
    }
}

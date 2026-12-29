import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 2. A key belonging to another estate is refused at signing

    /// Estate A is federated, then A's stored key is replaced with estate B's key.
    /// The federating reopen of A still opens. Signing throws `.mismatch` naming
    /// both public keys. The manifest and the stored bytes are left as they are.
    @Test("signing refuses a key stored for this estate that belongs to another estate")
    func signingRefusesKeyFromAnotherEstate() async throws {
        let storageA = makeStorage()
        let storageB = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        let createdA = try await Estate.create(storage: storageA, owner: testOwner, now: TestInstant.now)
        let estateA = await createdA.estateUUID
        let firstA = try await Estate.open(
            storage: storageA,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let manifestBeforeSwap = try await firstA.manifest.ed25519PublicKey
        let manifestKeyA = try #require(manifestBeforeSwap)

        // Estate B mints its own identity through a federating open in the same store.
        let createdB = try await Estate.create(storage: storageB, owner: testOwner, now: TestInstant.now)
        let estateB = await createdB.estateUUID
        _ = try await Estate.open(
            storage: storageB,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let keyB = try #require(keyStore._storedPrivateKey(forEstateID: estateB))
        let publicB = try publicKeyBytes(ofSeed: keyB)

        // Place B's key in A's slot. The store refuses to overwrite, so delete first.
        try keyStore.deletePrivateKey(forEstateID: estateA)
        try keyStore.storePrivateKey(keyB, forEstateID: estateA)

        let reopenedA = try await Estate.open(
            storage: storageA,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let thrown = await thrownError { try await reopenedA.signingKey() }
        let typed = thrown as? EstateError
        let manifestB64 = manifestKeyA.base64EncodedString()
        let storedB64 = publicB.base64EncodedString()

        #expect(
            typed == .identityKeyUnavailable(
                estateID: estateA,
                reason: .mismatch(manifestPublicKey: manifestB64, storedPublicKey: storedB64)
            ),
            "signing must throw .mismatch naming the manifest key and the stored key"
        )
        #expect(
            String(describing: thrown) == "estate \(hyphenatedText(estateA)) identity key does not match the manifest ed25519_public_key (manifest \(manifestB64), stored \(storedB64))",
            "the mismatch description text must match the contract"
        )
        #expect(
            try await reopenedA.manifest.ed25519PublicKey == manifestKeyA,
            "a mismatch must leave the manifest public key unchanged"
        )
        #expect(
            keyStore._storedPrivateKey(forEstateID: estateA) == keyB,
            "a mismatch must not rewrite the stored key"
        )
    }

    // MARK: - 6. Foreign bytes in the store are refused at signing

    /// An in-memory key store holding 32 bytes that are not this estate's minted
    /// key. The open still succeeds. Signing throws `.mismatch`, with the stored
    /// public key derived from the foreign bytes. The foreign bytes are not rewritten.
    @Test("an identity key store holding foreign bytes is refused at signing")
    func identityKeyHoldingForeignBytesIsRefusedAtSigning() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID
        let minted = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        let mintedPublicBefore = try await minted.manifest.ed25519PublicKey
        let mintedPublic = try #require(mintedPublicBefore)

        // 32 bytes that are not this estate's minted key, held in this estate's slot.
        let foreign = Data(repeating: 0xA5, count: 32)
        let foreignPublic = try publicKeyBytes(ofSeed: foreign)
        let foreignStore = InMemoryEstateIdentityKeyStore()
        try foreignStore.storePrivateKey(foreign, forEstateID: estateID)

        let reopened = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: foreignStore,
            federate: true,
            now: TestInstant.now
        )
        let thrown = await thrownError { try await reopened.signingKey() }
        let typed = thrown as? EstateError
        let manifestB64 = mintedPublic.base64EncodedString()
        let storedB64 = foreignPublic.base64EncodedString()

        #expect(
            typed == .identityKeyUnavailable(
                estateID: estateID,
                reason: .mismatch(manifestPublicKey: manifestB64, storedPublicKey: storedB64)
            ),
            "signing must throw .mismatch naming the manifest key and the foreign bytes' public key"
        )
        #expect(
            String(describing: thrown) == "estate \(hyphenatedText(estateID)) identity key does not match the manifest ed25519_public_key (manifest \(manifestB64), stored \(storedB64))",
            "the mismatch description text must match the contract"
        )
        #expect(
            foreignStore._storedPrivateKey(forEstateID: estateID) == foreign,
            "the open must not rewrite the foreign bytes"
        )
    }

    /// The public half of a raw 32-byte Ed25519 seed.
    private func publicKeyBytes(ofSeed seed: Data) throws -> Data {
        try Curve25519.Signing.PrivateKey(rawRepresentation: seed).publicKey.rawRepresentation
    }
}

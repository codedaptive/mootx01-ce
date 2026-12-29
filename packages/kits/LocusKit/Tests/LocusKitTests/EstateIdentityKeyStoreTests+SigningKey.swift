import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityKeyStoreTests {
    // MARK: - 3. signingKey returns the private key

    /// `Estate.signingKey()` returns the key cached and validated at open time.
    /// Its raw representation is the 32-byte Curve25519 private key that matches
    /// the public key in the manifest.
    @Test("Estate.signingKey returns a 32-byte key after open")
    func signingKeyReturns32ByteKey() async throws {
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

        let key = try await estate.signingKey()
        #expect(key.rawRepresentation.count == 32, "Curve25519 private key is always 32 bytes")
        let estateID = await estate.estateUUID
        #expect(
            key.rawRepresentation == keyStore._storedPrivateKey(forEstateID: estateID),
            "the cached signing key must be the private key in the identity key store"
        )
    }

    // MARK: - 4. Public key in manifest matches the stored private key

    /// The public key in the manifest is the Ed25519 verifying key for the
    /// private key in the store. A signature over arbitrary data produced with
    /// the private key must verify against the manifest's public key.
    @Test("Ed25519 public key in manifest matches the private key in the key store")
    func publicKeyMatchesPrivateKey() async throws {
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

        let privateKey = try await estate.signingKey()

        // Read the public key from the manifest.
        let manifest = try await estate.manifest
        let rawPublic = try #require(manifest.ed25519PublicKey)
        let publicKey = try Curve25519.Signing.PublicKey(rawRepresentation: rawPublic)

        // Sign arbitrary data and verify against the manifest public key.
        let testPayload = Data("secfix-ed25519-keychain-test".utf8)
        let signature = try privateKey.signature(for: testPayload)
        #expect(
            publicKey.isValidSignature(signature, for: testPayload),
            "a signature produced with the in-store private key must verify against the manifest's public key"
        )
    }
}

import Testing
import Foundation
import CryptoKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Tests for Ed25519 grant-signing behavior after the Keychain migration
/// (secfix/ed25519-keychain, data-movement privacy tiers).
///
/// Verifies:
///   (a) `estate_meta` does NOT contain the private key after `Estate.open`
///       when GeniusLocusKit opens estates through `kit.open`.
///   (b) Grant signing still works: `issueGrant` produces a grant whose
///       signature verifies against the manifest's Ed25519 public key.
///   (c) Non-federating, absent-key and mismatched-key opens report the exact
///       LocusKit diagnostic through `GeniusLocusKitError.invalidManifest`.
///   (d) A grant issued with the shared fixture's planted seed verifies with
///       its public key, also used by the Rust issuance twin.
///
/// All tests use `makeStorage()`, which returns `InMemoryStorage`. The
/// `defaultIdentityKeyStore(for:)` resolution in `LocusKit.Estate.open` maps
/// the `.inMemory` backend to `InMemoryEstateIdentityKeyStore` regardless of
/// which layer (LocusKit or GeniusLocusKit) opens the estate, so no real
/// Keychain item is ever created or read in this suite. Tests that need
/// explicit injection pass an `InMemoryEstateIdentityKeyStore` directly.
/// Only a federating open mints or adopts an identity; a later federating
/// reopen validates the stored key against the manifest's public key.
@Suite("GrantSigningSecureStoreTests")
struct GrantSigningSecureStoreTests {

    // MARK: - Helpers

    private func makeStorage() -> InMemoryStorage {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        return InMemoryStorage(configuration: config)
    }

    private let testOwner = OwnerCredentials(ownerIdentifier: "owner-grt-secstore")

    private func options(
        _ custody: CustodyMode,
        grantee: UUID = UUID(),
        lifetime: GrantLifetime = .permanent
    ) -> GrantOptions {
        GrantOptions(
            granteeEstateID: grantee,
            scope: .wholeEstate,
            custodyMode: custody,
            lifetime: lifetime
        )
    }

    // MARK: - (a) Private key absent from estate_meta after GLK-mediated open

    /// When GeniusLocusKit opens an estate, the underlying `LocusKit.Estate.open`
    /// must not write the private signing key to `estate_meta`. This test opens
    /// the estate via the standard GLK path on an in-memory-backed estate
    /// (`makeStorage()` returns `InMemoryStorage`, so `defaultIdentityKeyStore(for:)`
    /// resolves to `InMemoryEstateIdentityKeyStore` — no real Keychain is accessed)
    /// and then re-reads the manifest to confirm the private key row is absent.
    @Test("estate_meta does not contain ed25519 private key after kit.open")
    func kitOpenDoesNotPersistPrivateKeyInMeta() async throws {
        let kit = GeniusLocusKit()
        let storage = makeStorage()

        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: testOwner, federate: true, now: fixedReferenceTime)

        // Re-read the estate manifest via a fresh LocusKit handle to inspect
        // what was actually written to estate_meta.
        let inspectEstate = try await LocusKit.Estate.open(
            storage: storage,
            owner: testOwner,
            now: fixedReferenceTime
        )
        defer { Task { try? await inspectEstate.close() } }
        let manifest = try await inspectEstate.manifest

        #expect(
            manifest.ed25519PrivateKeyWrapped == nil,
            "ed25519_private_key_wrapped must not be present in the manifest after the Keychain migration"
        )

        try await kit.close(handle)
    }

    // MARK: - (b) Grant signing works end-to-end with injected key store

    /// Grant signing must still produce a valid signature after the Keychain
    /// migration. This test establishes the estate manifest without federation,
    /// then lets GLK mint its identity with an injected key store, issues a grant, and
    /// verifies the grant's signature against the manifest's public key.
    @Test("issueGrant produces a signature that verifies against the manifest public key (injected store)")
    func grantSignatureVerifiesWithInjectedKeyStore() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        // Establish the manifest through a non-federating LocusKit open.
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: fixedReferenceTime)
        let seedEstate = try await LocusKit.Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            now: fixedReferenceTime
        )
        // Federation defaults to false, so this open does not mint a keypair.
        let seedEstateID = await seedEstate.estateUUID
        try await seedEstate.close()

        // The first federating open mints the identity, stores its private key
        // in keyStore, and publishes its public key in the manifest.
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: fixedReferenceTime
        )
        defer { Task { try? await kit.close(handle) } }

        // Issue a mode-1 (mediated) grant — this internally calls signingIdentity(for:)
        // which reads from the in-memory cache loaded at open time.
        let result = try await kit.issueGrant(handle, options(.mediated), now: fixedReferenceTime)

        // Read the manifest public key and verify the signature.
        let inspectEstate = try await LocusKit.Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            now: fixedReferenceTime
        )
        defer { Task { try? await inspectEstate.close() } }
        let manifest = try await inspectEstate.manifest
        let rawPub = try #require(manifest.ed25519PublicKey)
        let publicKey = try Curve25519.Signing.PublicKey(rawRepresentation: rawPub)

        #expect(
            publicKey.isValidSignature(result.grant.signature, for: result.grant.signingPayload),
            "grant signature must verify against the estate Ed25519 public key in the manifest"
        )
        // The estate UUID in the grant result must match the estate we opened.
        #expect(
            handle.estateUUID == seedEstateID,
            "estate UUID must be stable: seeded estate UUID must match opened handle UUID"
        )
    }

    // MARK: - (c) Signing fails gracefully when the key store has no key

    /// If the private key is absent from the key store (simulating a Keychain
    /// wipe), `issueGrant` must throw rather than silently producing a
    /// corrupt or empty signature. The error must be `invalidManifest`, naming
    /// the private-key field and preserving LocusKit's absent-key diagnostic.
    @Test("issueGrant throws when the private key is absent from the key store")
    func issueGrantThrowsWhenKeyStoreEmpty() async throws {
        let storage = makeStorage()

        // First open: seeds the estate with a fresh keypair (stored in firstStore).
        let firstStore = InMemoryEstateIdentityKeyStore()
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: fixedReferenceTime)
        let seedEstate = try await LocusKit.Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: firstStore,
            federate: true,
            now: fixedReferenceTime
        )
        try await seedEstate.close()

        // Second open with an EMPTY key store — simulates a Keychain wipe.
        // The public key is in the manifest, so the estate opens successfully,
        // but the private key is absent from emptyStore.
        let emptyStore = InMemoryEstateIdentityKeyStore()
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: emptyStore,
            federate: true,
            now: fixedReferenceTime
        )
        defer { Task { try? await kit.close(handle) } }

        await #expect(throws: GeniusLocusKitError.invalidManifest(
            key: ManifestKey.ed25519PrivateKeyWrapped.rawValue,
            detail: "estate \(handle.estateUUID.uuidString.lowercased()) has no identity key in its key store"
        )) {
            _ = try await kit.issueGrant(
                handle, options(.mediated), now: Date(timeIntervalSince1970: 1_792_627_200)
            )
        }
    }

    @Test("issueGrant maps a non-federating signing failure to invalidManifest")
    func issueGrantOnNonFederatingOpenPreservesSigningFailureDetail() async throws {
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            federate: false,
            now: fixedReferenceTime
        )
        defer { Task { try? await kit.close(handle) } }

        await #expect(throws: GeniusLocusKitError.invalidManifest(
            key: ManifestKey.ed25519PrivateKeyWrapped.rawValue,
            detail: "estate \(handle.estateUUID.uuidString.lowercased()) was opened without federation; it has no signing identity"
        )) {
            _ = try await kit.issueGrant(
                handle, options(.mediated), now: Date(timeIntervalSince1970: 1_792_627_200)
            )
        }
    }

    @Test("issueGrant maps a mismatched stored key to invalidManifest with both public keys")
    func issueGrantWithMismatchedKeyPreservesSigningFailureDetail() async throws {
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: fixedReferenceTime)
        let seedEstate = try await LocusKit.Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            federate: true,
            now: fixedReferenceTime
        )
        let estateID = await seedEstate.estateUUID
        let manifestPublicKey = try #require(try await seedEstate.manifest.ed25519PublicKey)
            .base64EncodedString()
        try await seedEstate.close()

        let otherKey = try Curve25519.Signing.PrivateKey(rawRepresentation: Data(repeating: 0x3C, count: 32))
        let mismatchedStore = InMemoryEstateIdentityKeyStore()
        try mismatchedStore.storePrivateKey(otherKey.rawRepresentation, forEstateID: estateID)
        let storedPublicKey = otherKey.publicKey.rawRepresentation.base64EncodedString()
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: mismatchedStore,
            federate: true,
            now: fixedReferenceTime
        )
        defer { Task { try? await kit.close(handle) } }

        await #expect(throws: GeniusLocusKitError.invalidManifest(
            key: ManifestKey.ed25519PrivateKeyWrapped.rawValue,
            detail: "estate \(estateID.uuidString.lowercased()) identity key does not match the manifest ed25519_public_key (manifest \(manifestPublicKey), stored \(storedPublicKey))"
        )) {
            _ = try await kit.issueGrant(
                handle, options(.mediated), now: Date(timeIntervalSince1970: 1_792_627_200)
            )
        }
    }

    @Test("issueGrant signs with the planted cross-port fixture key")
    func issueGrantSignsWithPlantedFixtureKeyVerifiableByFixturePublicKey() async throws {
        let fixture = try GrantSigningTokenVectorTests.load()
        let seed = GrantSigningTokenVectorTests.unhex(fixture.seed_hex)
        let publicKey = try Curve25519.Signing.PublicKey(
            rawRepresentation: GrantSigningTokenVectorTests.unhex(fixture.public_key_hex)
        )
        let grantee = try #require(UUID(uuidString: fixture.grantee_estate_id))
        let vector = try #require(fixture.cases.first)
        let now = try GrantSigningTokenVectorTests.date(vector.issued_at)
        let storage = makeStorage()
        let created = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: now)
        let estateID = await created.estateUUID
        try await created.close()

        // Plant before the first federating open: LocusKit must adopt this seed.
        let keyStore = InMemoryEstateIdentityKeyStore()
        try keyStore.storePrivateKey(seed, forEstateID: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: now
        )
        defer { Task { try? await kit.close(handle) } }
        let grant = try await kit.issueGrant(handle, options(.mediated, grantee: grantee), now: now).grant
        let payload = Grant.canonicalPayload(
            id: grant.id,
            granteeEstateID: grant.granteeEstateID,
            scope: grant.scope,
            contentLevel: grant.contentLevel,
            lifetime: grant.lifetime,
            custodyMode: grant.custodyMode,
            reSharePermission: grant.reSharePermission,
            inferenceRemainingBudget: grant.inferenceRemainingBudget,
            issuedAt: grant.issuedAt
        )

        #expect(try keyStore.loadPrivateKey(forEstateID: estateID) == seed)
        #expect(publicKey.isValidSignature(grant.signature, for: payload),
                "an issued grant must verify with the shared fixture public key, not a newly minted identity")
    }
}

import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// Tests for the Ed25519 Keychain migration.
///
/// Verifies three properties:
///
/// 1. After `Estate.open`, the `ed25519_private_key_wrapped` row is absent
///    from `estate_meta` — the private key must not be stored in the manifest.
///
/// 2. The private key IS retrievable via `Estate.signingKey()`
///    (the in-memory cache loaded from the injected identity key store).
///
/// 3. The public key IS present in the manifest and is the matching public key
///    for the private key in the store — so signatures produced with the private
///    key verify against the manifest's public key.
///
/// All tests use `InMemoryEstateIdentityKeyStore` to avoid Keychain entitlement
/// requirements and cross-test Keychain pollution. `InMemoryEstateIdentityKeyStore`
/// exercises the same code path as `KeychainEstateIdentityKeyStore` because
/// `Estate.open` is parameterised on the `EstateIdentityKeyStore` protocol.
@Suite("EstateIdentityKeyStoreTests", .scratchDirectory)
struct EstateIdentityKeyStoreTests {

    // MARK: - Helpers

    func makeStorage() -> InMemoryStorage {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        return InMemoryStorage(configuration: config)
    }

    let testOwner = OwnerCredentials(ownerIdentifier: "test-owner-keychain")
}

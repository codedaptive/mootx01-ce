// One function of 143 lines (`Estate.open`, 212 with its doc comment): it stays
// whole under the small-files conversion's no-logic-change rule.

import Foundation
import CryptoKit
import PersistenceKit

extension Estate {

    // MARK: - Open

    /// Open an existing estate backed by `storage`.
    ///
    /// Validates that the manifest's `bitmap_layout_version` matches
    /// the kit's `expectedBitmapLayoutVersion`. Throws
    /// `EstateError.manifestMismatch` if the stored layout version is
    /// unrecognised, because the kit refuses to read a database
    /// written by a future schema whose bitmap bit positions may have
    /// shifted.
    ///
    /// On a federating first open (when `ed25519_public_key` is absent), an
    /// existing key in `identityKeyStore` is adopted without changing its bytes.
    /// Otherwise a fresh Ed25519 keypair is minted and its private half is stored
    /// before the public half is written to the manifest. If another opener
    /// stores a key first, this open reloads and adopts that key. A failed manifest
    /// write leaves a stored key that the next federating open can adopt.
    /// The private key is never written to the manifest or `estate_meta`.
    ///
    /// When the manifest already has a public key, the stored private key's
    /// public half must match its base64 text exactly. An absent or mismatched
    /// key does not prevent opening, but `signingKey()` throws
    /// `EstateError.identityKeyUnavailable(estateID:reason:)`. No replacement
    /// key is minted and neither the manifest nor key store is rewritten.
    /// Store load errors fail the open. A validated key is cached for this
    /// instance's lifetime; `signingKey()` makes no further store calls.
    ///
    /// - Parameters:
    ///   - storage: an already-constructed storage backend (SQLite or
    ///     in-memory). The caller owns its lifecycle.
    ///   - owner: credentials identifying the opening party. The
    ///     substrate only validates that `ownerIdentifier` is non-empty.
    ///   - identityKeyStore: the store used to persist and retrieve the
    ///     estate's Ed25519 private signing key. When nil (the default) it is
    ///     resolved from the storage backend: durable backends (SQLite,
    ///     PostgreSQL) use `KeychainEstateIdentityKeyStore`; an `.inMemory`
    ///     backend uses `InMemoryEstateIdentityKeyStore`, so an ephemeral
    ///     estate (a branch, an in-memory serving mode, or a test estate)
    ///     never leaves a permanent identity key in the login keychain.
    ///     Callers serving a DURABLE estate from hydrated in-memory storage
    ///     must pass `KeychainEstateIdentityKeyStore()` explicitly so the
    ///     estate's real signing key is found — see GLK
    ///     `open(inMemory:owner:hydrateFrom:now:)`. Tests may inject
    ///     `InMemoryEstateIdentityKeyStore` explicitly (required when the
    ///     test estate lives on temp-dir SQLite storage).
    ///   - federate: whether this open establishes the estate's Ed25519
    ///     federation identity. Off by default: minting is additive cost and
    ///     a key-store write. When false the identity step is skipped
    ///     entirely: no keypair, no key-store write, no manifest public key,
    ///     no key-store read on reopen; `signingKey()` throws `.notFederating`
    ///     for the lifetime of this instance. The product passes true for a
    ///     registered estate, the one this machine owns.
    ///   - frozen: opens a read-only snapshot. Even when `federate` is true,
    ///     the identity key store is never touched and `signingKey()` throws
    ///     `.notFederating`.
    ///   - now: the instant this open runs at, passed to
    ///     `DrawerStore(storage:frozen:now:)`: a non-frozen open stamps the
    ///     manifest `created_at` / `last_modified` from it when the storage
    ///     is fresh (an existing estate keeps its dates), and every open seeds
    ///     the estate clock from it. The caller supplies it. Rust takes no `now`
    ///     here: its caller passes it to the store constructor.
    /// - Throws:
    ///   - `EstateError.emptyOwnerIdentifier` if the owner identifier
    ///     is empty (raised before any storage call).
    ///   - `EstateError.substrateUnavailable(_:)` if the schema cannot
    ///     be opened.
    ///   - `EstateError.manifestMismatch(key:found:expected:)` if the
    ///     bitmap layout version is incompatible.
    ///   - `EstateError.keychainError(status:)` if a Keychain load or store fails.
    ///     Errors from an injected key store, invalid private key bytes, and
    ///     manifest writes also propagate; none are treated as a missing key.
    public static func open(
        storage: any Storage,
        owner: OwnerCredentials,
        identityKeyStore: (any EstateIdentityKeyStore)? = nil,
        federate: Bool = false,
        frozen: Bool = false,
        fingerprintStorage: (any Storage)? = nil,
        now: Date
    ) async throws -> Estate {
        guard !owner.ownerIdentifier.isEmpty else {
            throw EstateError.emptyOwnerIdentifier
        }
        let identityKeyStore = identityKeyStore ?? Self.defaultIdentityKeyStore(for: storage)
        let store: DrawerStore
        do {
            store = try await DrawerStore(storage: storage, frozen: frozen, now: now)
        } catch {
            throw EstateError.substrateUnavailable("\(error)")
        }
        let manifest = try await store.readManifest()
        // Validate bitmap layout version compatibility per spec
        // section 13.2: bitmap bit positions are part of the on-disk
        // contract, so a mismatched version requires an explicit
        // migration before this kit can read the data.
        if manifest.bitmapLayoutVersion != Self.expectedBitmapLayoutVersion {
            throw EstateError.manifestMismatch(
                key: ManifestKey.bitmapLayoutVersion.rawValue,
                found: manifest.bitmapLayoutVersion,
                expected: Self.expectedBitmapLayoutVersion
            )
        }
        // Parse the estate UUID early: it is used as the Keychain account key
        // (kSecAttrAccount = estate UUID string) to isolate each estate's
        // signing key. A malformed UUID surfaces as manifestMismatch here before
        // any key-store access, matching the same error the designated init would
        // produce and avoiding a stale Keychain lookup against an invalid account.
        guard let estateID = UUID(uuidString: manifest.estateUUID) else {
            throw EstateError.manifestMismatch(
                key: ManifestKey.estateUUID.rawValue,
                found: manifest.estateUUID,
                expected: "<valid UUID string>"
            )
        }
        let signingIdentity: SigningIdentity
        if frozen || !federate {
            signingIdentity = .unavailable(.notFederating)
        } else {
            // Compare the raw manifest text: decoding an invalid public key as
            // nil must not turn an existing identity into a first-open mint.
            let manifestPublicKey = try await store.getMeta(key: ManifestKey.ed25519PublicKey.rawValue)
            let storedKey = try identityKeyStore.loadPrivateKey(forEstateID: estateID).map {
                try Curve25519.Signing.PrivateKey(rawRepresentation: $0)
            }
            if let manifestPublicKey {
                if let storedKey {
                    let storedPublicKey = storedKey.publicKey.rawRepresentation.base64EncodedString()
                    if storedPublicKey == manifestPublicKey {
                        signingIdentity = .loaded(storedKey)
                    } else {
                        signingIdentity = .unavailable(.mismatch(
                            manifestPublicKey: manifestPublicKey,
                            storedPublicKey: storedPublicKey
                        ))
                    }
                } else {
                    signingIdentity = .unavailable(.absent)
                }
            } else {
                let privateKey: Curve25519.Signing.PrivateKey
                if let storedKey {
                    privateKey = storedKey
                } else {
                    // Key generation, like estate UUID creation, is intrinsically random.
                    let mintedKey = Curve25519.Signing.PrivateKey()
                    do {
                        try identityKeyStore.storePrivateKey(mintedKey.rawRepresentation, forEstateID: estateID)
                        privateKey = mintedKey
                    } catch EstateError.identityKeyExists(estateID: _) {
                        // Another opener won the store race. Adopt its key,
                        // never publish the public half of our discarded key.
                        guard let raw = try identityKeyStore.loadPrivateKey(forEstateID: estateID) else {
                            throw EstateError.identityKeyUnavailable(estateID: estateID, reason: .absent)
                        }
                        privateKey = try Curve25519.Signing.PrivateKey(rawRepresentation: raw)
                    }
                }
                // Persist the private key before publishing its public half.
                // A failed manifest write leaves a key the next open adopts.
                try await store.setMeta(
                    key: ManifestKey.ed25519PublicKey.rawValue,
                    value: privateKey.publicKey.rawRepresentation.base64EncodedString()
                )
                signingIdentity = .loaded(privateKey)
            }
        }
        let containerFP: ContainerFingerprintStore
        do {
            let aggregateStorage: any Storage
            if frozen {
                guard let fingerprintStorage, case .inMemory = fingerprintStorage.configuration.backend else {
                    throw EstateError.substrateUnavailable("frozen open requires private in-memory fingerprint storage")
                }
                aggregateStorage = fingerprintStorage
            } else { aggregateStorage = storage }
            containerFP = try await ContainerFingerprintStore(storage: aggregateStorage)
        } catch {
            throw EstateError.substrateUnavailable("\(error)")
        }
        // NodeStore shares the same storage — schema already opened.
        let nodeStore = NodeStore(storage: storage)
        // ensure root node exists. createRoot is idempotent —
        // returns existing root if already seeded. A frozen open never seeds:
        // the snapshot must already carry its root. createRoot and the
        // fingerprint rebuild below stamp the manifest's own lastModified,
        // not the `now` parameter, so neither reads a clock (the engine
        // determinism rule).
        if frozen {
            guard try await nodeStore.rootNode() != nil else {
                throw EstateError.substrateUnavailable("frozen estate has no root node")
            }
        } else {
            _ = try await nodeStore.createRoot(displayName: "Estate", now: manifest.lastModified)
        }
        // Backfill so the aggregate covers every active row and is
        // therefore sound to prune against. One full scan at open. The
        // rebuild stamps every row it writes with manifest.lastModified, and
        // nothing in LocusKit writes last_modified after first open, so a rebuilt row's
        // updatedAt is the estate's manifest stamp, not the time of the
        // rebuild; later captures stamp their own `now`. Frozen opens run
        // this too: the rebuild writes only to the private in-memory
        // fingerprintStorage.
        let active = (try await store.allDrawers()).filter { $0.tombstonedAt == nil }
        let nodeNames = try await store.resolveNodeNames(
            parentNodeIds: active.map(\.parentNodeId))
        try await containerFP.rebuildAll(activeDrawers: active, nodeNames: nodeNames, now: manifest.lastModified)
        return try Estate(
            store: store,
            containerFP: containerFP,
            nodeStore: nodeStore,
            manifest: manifest,
            signingIdentity: signingIdentity
        )
    }
}

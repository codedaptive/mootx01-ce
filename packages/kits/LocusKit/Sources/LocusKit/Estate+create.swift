import Foundation
import PersistenceKit

extension Estate {

    // MARK: - Create

    /// Create a new estate backed by `storage`, seeding it with the
    /// supplied manifest values. `DrawerStore(storage:now:)` opens the
    /// schema idempotently and writes the v1 manifest defaults, so
    /// callers can use `create` on a fresh storage without
    /// pre-checking existence.
    ///
    /// `owner_identifier` is always written from the `owner` argument.
    /// `estate_name` is written from `initialValues.estateName` when
    /// supplied and non-empty; other manifest fields keep their v1
    /// defaults.
    ///
    /// - Parameters:
    ///   - storage: an already-constructed storage backend.
    ///   - owner: credentials for the new estate's owner.
    ///   - initialValues: optional initial manifest values. Only
    ///     `estateName` is consumed here; other fields are written by
    ///     the substrate's first-open path.
    ///   - now: the instant this create runs at, passed to
    ///     `DrawerStore(storage:now:)`: it stamps the manifest
    ///     `created_at` / `last_modified` on a fresh storage (kept on an
    ///     existing one) and seeds the estate clock. The caller supplies it.
    /// - Throws:
    ///   - `EstateError.emptyOwnerIdentifier` if the owner identifier
    ///     is empty.
    ///   - `EstateError.substrateUnavailable(_:)` if the schema cannot
    ///     be opened.
    public static func create(
        storage: any Storage,
        owner: OwnerCredentials,
        manifest initialValues: ManifestValues? = nil,
        now: Date
    ) async throws -> Estate {
        guard !owner.ownerIdentifier.isEmpty else {
            throw EstateError.emptyOwnerIdentifier
        }
        let store: DrawerStore
        do {
            store = try await DrawerStore(storage: storage, now: now)
        } catch {
            throw EstateError.substrateUnavailable("\(error)")
        }
        // Always stamp the owner identifier; DrawerStore writes a
        // default sentinel at first open which this overrides.
        try await store.setMeta(
            key: ManifestKey.ownerIdentifier.rawValue,
            value: owner.ownerIdentifier
        )
        if let name = initialValues?.estateName, !name.isEmpty {
            try await store.setMeta(
                key: ManifestKey.estateName.rawValue,
                value: name
            )
        }
        // Write optional manifest fields from initialValues when supplied.
        // These are consumed by the GLK provision path to seed the
        // kind-prefixed framework profile and zoom window from the
        // EstateProvisionParams at creation time so they survive restarts.
        if let iv = initialValues {
            if !iv.frameworkProfile.isEmpty {
                try await store.setMeta(
                    key: ManifestKey.frameworkProfile.rawValue,
                    value: iv.frameworkProfile
                )
            }
            // Zoom window bounds: write only when the provisioning params supply
            // non-default values (non-zero range). A zoomWindowLow of 0 with
            // zoomWindowHigh of 0 means "not specified" — the default manifest
            // row values are left intact for callers that do not pass a
            // zoom window.
            if iv.zoomWindowLow != 0 || iv.zoomWindowHigh != 0 {
                try await store.setMeta(
                    key: ManifestKey.zoomWindowLow.rawValue,
                    value: String(iv.zoomWindowLow)
                )
                try await store.setMeta(
                    key: ManifestKey.zoomWindowHigh.rawValue,
                    value: String(iv.zoomWindowHigh)
                )
            }
        }
        let containerFP: ContainerFingerprintStore
        do {
            containerFP = try await ContainerFingerprintStore(storage: storage)
        } catch {
            throw EstateError.substrateUnavailable("\(error)")
        }
        let nodeStore = NodeStore(storage: storage)
        let manifest = try await store.readManifest()
        // seed root node on create. createRoot is idempotent. The root's
        // stamp is the manifest's lastModified: the value DrawerStore stamped
        // from the `now` of the open that created the schema, which is this
        // create's `now` only on fresh storage. Create itself reads no clock.
        _ = try await nodeStore.createRoot(displayName: "Estate", now: manifest.lastModified)
        // Create never establishes a signing identity or contacts a key store.
        // Callers that need signing must reopen with federation enabled.
        return try Estate(
            store: store,
            containerFP: containerFP,
            nodeStore: nodeStore,
            manifest: manifest,
            signingIdentity: .unavailable(.notFederating)
        )
    }

    /// The identity key store implied by the storage backend when the caller
    /// does not inject one. Identity persistence follows storage durability:
    /// an estate on an `.inMemory` backend is ephemeral, so persisting its
    /// freshly-minted signing key to the login keychain would leave a permanent
    /// keychain item behind for every throwaway estate (branch estates,
    /// in-memory serving modes, tests). Durable backends keep the Keychain
    /// default so a real estate's identity survives restarts.
    /// A test never saves to a Keychain under any service; it provisions
    /// with lifetime: .ephemeral (R-326).
    static func defaultIdentityKeyStore(for storage: any Storage) -> any EstateIdentityKeyStore {
        if case .inMemory = storage.configuration.backend {
            return InMemoryEstateIdentityKeyStore()
        }
        return KeychainEstateIdentityKeyStore()
    }

    // MARK: - Close

    /// Close the estate. After calling `close()`, the estate must not be used.
    ///
    /// The injected storage owns the underlying connection; closing it
    /// is the caller's responsibility once the estate is released.
    /// `close()` is a semantic signal for callers and the hook for an
    /// explicit teardown if one is added. It is a no-op today, and keeping it
    /// in the public surface lets that change land without an API break.
    public func close() async throws {
        // Intentional no-op for the present substrate; the caller's
        // storage reference owns teardown.
    }
}

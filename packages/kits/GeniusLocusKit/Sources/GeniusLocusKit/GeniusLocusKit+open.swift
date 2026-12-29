// GeniusLocusKit+open.swift
//
// Over 150 lines: open(storage:owner:...) is one function; with its doc comment and private
// manifest read the file passes the limit. The coordinator surface is described
// in GeniusLocusKit+estate.swift.

import Foundation
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

public extension GeniusLocusKit {

    // MARK: - open

    /// Open an estate and admit it into the kit's registry.
    ///
    /// Composes `LocusKit.Estate.open(storage:owner:identityKeyStore:federate:frozen:fingerprintStorage:now:)` against
    /// the supplied `Storage`, captures the manifest snapshot the coordinator
    /// needs (UUID, zoom window, name), and issues an `EstateHandle` keyed on
    /// the estate's manifest UUID.
    ///
    /// Before the estate opens it awaits `GeniusLocusKit.fdcReadiness`, the
    /// once-per-process FDC classifier build; FDCReadiness.swift explains why
    /// it runs off the cooperative pool and why missing artifacts stop here.
    ///
    /// Refuses to admit an estate whose UUID is already in the
    /// registry: per spec § 7.7 estate UUIDs are immutable, so a
    /// duplicate is almost always the same database file being opened
    /// twice. The second open is rejected explicitly rather than
    /// silently shadowing the live entry.
    ///
    /// - Parameters:
    ///   - storage: an already-constructed storage backend (typically
    ///     a `PersistenceKitSQLite.SQLiteStorage` or an
    ///     `PersistenceKitInMemory.InMemoryStorage`). The caller owns its
    ///     lifecycle; closing the handle does not close the storage.
    ///   - owner: credentials for the estate's owner. Forwarded to
    ///     `LocusKit.Estate.open` unchanged.
    ///   - identityKeyStore: the key store used to persist and retrieve the
    ///     estate's Ed25519 private signing key. When nil (the default)
    ///     `LocusKit.Estate.open` resolves it from the storage backend —
    ///     Keychain for durable backends,
    ///     in-memory for `.inMemory` storage — so ephemeral estates never
    ///     persist identity keys to the login keychain. Pass
    ///     `KeychainEstateIdentityKeyStore()` explicitly when serving a
    ///     DURABLE estate from hydrated in-memory storage (the hydrate
    ///     launch path does); tests may inject
    ///     `InMemoryEstateIdentityKeyStore` explicitly for temp-dir SQLite
    ///     estates.
    /// - Returns: a fresh `EstateHandle` the caller uses to address
    ///   this estate.
    /// - Throws:
    ///   - `.underlyingEstateFailure` if `LocusKit.Estate.open` fails, or a
    ///     GLK source-store table the estate records fails validation when
    ///     its declaration is attached (`openExisting`, no DDL, no write).
    ///   - `.invalidManifest` if the manifest the kit reads back from
    ///     the opened estate is malformed (invalid UUID, inverted zoom
    ///     window).
    ///   - `.duplicateEstate` if an estate with this UUID is already
    ///     in the registry, or its `close` is still running.
    ///   - `.estateNotOpen` if a close of this estate ran during open's
    ///     noun-count telemetry read; the handle would name a closed estate.
    /// - Parameter federate: whether this open establishes the estate's Ed25519
    ///   federation identity. Only a registered estate, one this machine owns,
    ///   federates; a transient estate never touches an identity key store.
    ///   The caller decides from its `EstateRecord.kind`. Off by default:
    ///   minting is additive cost and a Keychain write.
    /// - Parameter now: the instant the estate opens at. LocusKit stamps a first
    ///   open's manifest with it and seeds the estate clock from it.
    func open(
        storage: any Storage,
        owner: OwnerCredentials,
        identityKeyStore: (any EstateIdentityKeyStore)? = nil,
        federate: Bool = false,
        frozen: Bool = false,
        now: Date
    ) async throws -> EstateHandle {
        // Every GLK path that reads the FDC bundle runs on an estate admitted
        // here, so build it first (SPEC B-1a; rationale in FDCReadiness.swift).
        await Self.fdcReadiness.ensureLoaded()
        let estate: LocusKit.Estate
        do {
            estate = try await LocusKit.Estate.open(
                storage: storage,
                owner: owner,
                identityKeyStore: identityKeyStore,
                federate: federate,
                frozen: frozen,
                fingerprintStorage: frozen ? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)) : nil,
                now: now
            )
        } catch {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(error)")
        }
        await estate.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        // Attach GLK's own source-store declarations that the estate already
        // records (no DDL, no write; a frozen open too), for every kind, so a
        // reopened estate's derivation, worker, payload, canonical value and
        // preference reads are declared on this storage instance (S-205 item 5,
        // S-225). A new estate records none yet; provision opens them.
        do {
            try await GeniusLocusKitSchema.attachRecordedSourceStoreDeclarations(on: storage)
        } catch {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(error)")
        }
        let manifest = try await readManifest(estate: estate)
        let handle = try EstateHandle(manifest: manifest)
        // Read before the admission check: nothing awaits between admission
        // and `registerNodeTopology`, so a close admitted in that gap cannot
        // leave topology registered for a closed estate.
        let nodeStore = await estate.nodeStore
        // A close of this estate that is still running has dropped the
        // registry entry but clears the rest after its awaits, which would
        // wipe this open's state.
        if registry[handle] != nil || closingHandles.contains(handle) {
            throw GeniusLocusKitError.duplicateEstate(estateUUID: handle.estateUUID)
        }
        registry[handle] = estate
        // A fresh derived-rebuild span generation for this open: a span token
        // issued before it (a run that outlived the last close) cannot close
        // a span of this open.
        assignDerivedRebuildGeneration(handle)
        let generation = derivedRebuildGenerations[handle]
        storages[handle] = storage
        if frozen {
            matrixFrozenHandles.insert(handle)
        }
        // Mark the estate mounted so the admin plane
        // can observe mount state without polling the registry directly.
        mountStates[handle] = .mounted
        // Auto-register substrate-native topology provider (node-tree integrity).
        // Shares the estate's NodeStore so .nodeTreeNative recall
        // works without a host-supplied provider.
        let topologyAdapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)
        registerNodeTopology(topologyAdapter, for: handle)
        GLKLog.kit.info("opened estate \(handle.estateUUID, privacy: .public)")

        // Telemetry: emit mount-state transition.
        // The autoclosure is only evaluated when monitoring is enabled;
        // the disabled-path cost is one Atomic<Bool> load (~1 ns).
        let estateIDStr = handle.estateUUID.uuidString
        Intellectus.report(.metric(
            name: GLKMetricName.mountStateTransition,
            value: 1.0,
            tags: ["estate_id": estateIDStr, "state": "mounted"],
            ts: Date().timeIntervalSince1970
        ))

        // Telemetry: emit noun count snapshot at admission time.
        // Non-zero for re-opened existing estates; zero for freshly created ones.
        // The drawer count is read inside the `Intellectus.isEnabled` block — only when
        // monitoring is enabled — so there is zero overhead on the disabled path.
        if Intellectus.isEnabled,
           let liveEstate = registry[handle] {
            let count = (try? await liveEstate.allDrawers().filter { $0.tombstonedAt == nil }.count) ?? 0
            // A close of this estate admitted during the read above has
            // already dropped the registry entry; open writes nothing more and hands
            // back no handle to a closed estate (SPEC C-1).
            guard isStillOpen(handle, since: generation) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            Intellectus.report(.metric(
                name: GLKMetricName.nounCount,
                value: Double(count),
                tags: ["estate_id": estateIDStr],
                ts: Date().timeIntervalSince1970
            ))
        }

        // Without monitoring nothing awaits after admission, so the estate is
        // still open here.
        return handle
    }

    /// Read the manifest from an opened LocusKit estate, translating
    /// any thrown error to `.underlyingEstateFailure`. Kept private
    /// because manifest reading is an internal detail of `open`; the
    /// public surface returns the cached fields on `EstateHandle`.
    private func readManifest(estate: LocusKit.Estate) async throws -> ManifestValues {
        do {
            return try await estate.manifest
        } catch {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(error)")
        }
    }
}

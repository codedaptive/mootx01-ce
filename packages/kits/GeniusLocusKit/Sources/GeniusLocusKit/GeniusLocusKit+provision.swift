// GeniusLocusKit+provision.swift
//
// Over 150 lines: provision(...) is one function; splitting its body would be a logic change.
// `provision`: create, open and wire a new estate.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Create and open a new estate with GLK-owned composition wiring.
    ///
    /// This is the composition-aware estate creation surface for the Manager
    /// admin plane. It:
    ///
    ///   1. Calls `LocusKit.Estate.create(storage:owner:manifest:now:)` to
    ///      seed the manifest with the params (name, zoom window, kind-prefixed
    ///      framework profile), stamped with `now`.
    ///   2. Calls `open(storage:owner:identityKeyStore:federate:now:)` to admit the estate into the
    ///      registry and issue an `EstateHandle`.
    ///   3. For `.glk` kind: creates a `Corpus` on `corpusStorage`'s storage (or
    ///      `storage` if `corpusStorage` is nil) and a `VectorStore` on the same storage,
    ///      then registers both with the handle.
    ///   4. For `.corpusOnly` kind: creates a `Corpus` and registers it.
    ///   5. For `.locusOnly` kind: no additional wiring.
    ///
    /// Creation only (S-234, S-195): `newDatabase` is the classifier's proof that
    /// `storage`'s database was new before any store opened on it
    /// (`EstateDatabaseClassifier.sqliteFile(at:)` for SQLite, taken from the
    /// path before the storage is built; `classify(storage:)` for PostgreSQL
    /// and InMemory). Before any write, provision refuses, with
    /// `underlyingEstateFailure` and nothing written:
    ///   - a source whose format stamp cannot be read, or that carries one;
    ///   - a token whose database cannot be matched to `storage`, or that was
    ///     minted for another database;
    ///   - a distinct backing store that fails the same checks against its
    ///     own token, or, without a token, that does not classify as new or
    ///     stamped current.
    /// `duplicateEstate` is left for a genuine UUID clash with an estate
    /// already open in this registry, or one whose `close` is still running.
    ///
    /// The `frameworkProfile` parameter is stored as `"<kind.rawValue>:<frameworkProfile>"`
    /// so the kind survives a process restart and can be inferred from the manifest
    /// without a separate key. Callers that re-open a provisioned estate via the
    /// existing `open(storage:owner:)` path will see this composite value in
    /// `EstateHandle.estateName` and the manifest.
    ///
    /// - Parameters:
    ///   - newDatabase: The token minted for `storage`'s database.
    ///   - storage: Backing store for the LocusKit estate and (if corpusStorage is
    ///     nil and kind is `.glk` or `.corpusOnly`) also for the Corpus. The schema
    ///     for LocusKit, Corpus, and VectorStore are all applied to this storage via
    ///     `migrate(to:)` when they share one backend.
    ///   - corpusStorage: Optional separate backing store for Corpus + VectorStore.
    ///     When nil, the estate's primary `storage` is used for all sub-stores.
    ///     Callers that want Corpus/VectorStore in a separate SQLite file pass a
    ///     second `Storage` instance here, with its token when its database is
    ///     new and nil when it already holds a current estate (or is a new
    ///     PostgreSQL or InMemory database, which provision classifies). A
    ///     backing that is the source storage's own instance is the source: its
    ///     token is not read. A distinct backing is admitted the same way for
    ///     every kind; a `.locusOnly` estate wires no Corpus or VectorStore on it.
    ///   - owner: Credentials for the new estate's owner.
    ///   - params: Provisioning parameters (name, kind, zoom window, profile, sync mode).
    ///   - embeddingModels: The recall ensemble for the Corpus. Defaults to the
    ///     estate-wide Random Indexing ensemble (`CorpusEnsemble.defaultEnsemble()`).
    ///     GLK owns independent per-wing LSA bases; they are not part of the
    ///     default Corpus ensemble.
    ///     Pass an explicit single-element list (e.g. `[.deterministic]`) only when a caller
    ///     specifically wants one signal. Ignored for `.locusOnly` kind.
    ///   - now: The estate's creation instant. The manifest is stamped with it,
    ///     and the format stamp, settings import mark and wing hints carry it.
    /// - Returns: An `EstateHandle` for the newly created and wired estate.
    /// - Throws:
    ///   - `GeniusLocusKitError.underlyingEstateFailure` on any step-0 refusal
    ///     above, or if LocusKit.Estate.create fails.
    ///   - `GeniusLocusKitError.duplicateEstate` if this UUID is already in the registry,
    ///     or its `close` is still running.
    ///   - `GeniusLocusKitError.invalidManifest` if the manifest is malformed.
    func provision(
        newDatabase: NewEstateDatabase,
        storage: any Storage,
        corpusStorage: EstateBackingStorage? = nil,
        owner: OwnerCredentials,
        params: EstateProvisionParams,
        embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
        now: Date
    ) async throws -> EstateHandle {
        // Validate params before touching storage.
        guard !params.estateName.isEmpty else {
            throw GeniusLocusKitError.invalidManifest(
                key: "estate_name",
                detail: "estate name must not be empty"
            )
        }
        guard params.zoomWindowLow <= params.zoomWindowHigh else {
            throw GeniusLocusKitError.invalidManifest(
                key: "zoom_window",
                detail: "zoomWindowLow (\(params.zoomWindowLow)) must be <= zoomWindowHigh (\(params.zoomWindowHigh))"
            )
        }

        // Step 0: provisioning is creation only (S-234). The source must carry no
        // stamp and match its token; a distinct backing store must be new by
        // its own token, or already stamped current. Every check reads only, so
        // a refusal writes nothing to either storage.
        try await Self.admitNewDatabase(newDatabase, storage: storage, as: .source)
        let backingIsNew = try await Self.backingIsNew(corpusStorage, source: storage)

        // Write the kind-prefixed framework profile to the manifest so the kind
        // survives process restarts. Format: "<kind.rawValue>:<frameworkProfile>".
        // E.g. "GLK:KnowledgeWork", "LocusOnly:PersonalLifeMgmt".
        let storedProfile = "\(params.kind.rawValue):\(params.frameworkProfile)"

        // Step 1: Create the LocusKit estate on the new source store.
        // Estate.create only consumes estateName, frameworkProfile, and zoom window
        // from initialValues. Other fields use DrawerStore's v1 defaults.
        //
        // Supply a placeholder UUID in the required non-optional fields; DrawerStore
        // mints the real estate_uuid at schema creation time.
        //
        // createdAt and lastModified are epoch-zero placeholders: Estate.create
        // writes only estateName, frameworkProfile and zoomWindow from these
        // values, and stamps the manifest's timestamps with the caller's `now`.
        let initialManifest = ManifestValues(
            manifestVersion: "v1",
            schemaVersion: "v1",
            estateUUID: UUID().uuidString,  // placeholder; real UUID minted by DrawerStore
            estateName: params.estateName,
            ownerIdentifier: owner.ownerIdentifier,
            latticeCitation: "udc",
            frameworkProfile: storedProfile, // kind-prefixed: "<kind>:<profile>"
            frameworkProfileDefinition: "{}",
            zoomWindowLow: params.zoomWindowLow,
            zoomWindowHigh: params.zoomWindowHigh,
            accessPosture: 0,
            provenanceDefaults: 0,
            activeStorageMode: syncModeToStorageMode(params.syncMode),
            tablesPresent: "",
            createdAt: Date(timeIntervalSince1970: 0),  // placeholder; Estate.create stamps `now`
            lastModified: Date(timeIntervalSince1970: 0),
            bitmapLayoutVersion: LocusKit.Estate.expectedBitmapLayoutVersion,
            provenanceBitmapVersion: "v1.0",
            federationGroupID: nil,
            miningPatternsHash: nil,
            tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil,
            operationalBitmapLayouts: nil
        )

        do {
            _ = try await LocusKit.Estate.create(
                storage: storage,
                owner: owner,
                manifest: initialManifest,
                now: now
            )
        } catch {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "LocusKit.Estate.create failed: \(errorText(error))"
            )
        }

        // Step 2: Open the estate through the standard coordinator path.
        // This validates the manifest, issues the handle, and sets mount state to .mounted.
        //
        // Identity key store selection by lifetime:
        //   .durable  → nil (default resolution: SQLite → KeychainEstateIdentityKeyStore,
        //               inMemory → InMemoryEstateIdentityKeyStore).
        //   .ephemeral → InMemoryEstateIdentityKeyStore() always, regardless of
        //               storage backend. The Ed25519 signing key is generated, lives
        //               in process memory, and leaves zero Keychain residue at
        //               process exit.
        let identityKeyStore: (any EstateIdentityKeyStore)? = params.lifetime == .ephemeral
            ? InMemoryEstateIdentityKeyStore()
            : nil // nil → defaultIdentityKeyStore(for:storage) in LocusKit.Estate.open
        // A provisioned estate is one this install owns: it federates, so its
        // identity is minted here into the caller's key store.
        let handle = try await open(storage: storage, owner: owner,
                                    identityKeyStore: identityKeyStore, federate: true, now: now)
        // The one instant provision stamps with: the caller's `now`, which
        // Estate.create wrote to the manifest in step 1, read back from it here.
        // The format stamp (2b) and the wing hints (2c) both carry it.
        let createdAt = try await estate(for: handle).manifest.createdAt

        // Step 2a: a fresh estate is born with the span encoder as its default
        // recall stage. Written BEFORE wiring so this same open activates it
        // (wireSubstores reads the key, and activation seeds the encoder_models
        // row so the first open finds an active row without an upgrade run).
        // LocusOnly estates have no Corpus, so there is nothing to activate.
        if params.kind != .locusOnly {
            do {
                try await provisionDefaultEncoderIfAbsent(for: handle)
            } catch {
                try? await close(handle)
                throw error
            }
        }

        // Step 2b: Wire sub-stores based on kind — BEFORE seeding the wings.
        // Wiring registers the Corpus (and mounts the encode queue), so the wing
        // hints seeded in step 2c are stamped with the corpus's real model id, not
        // a sentinel. This matches the serve open path, which also wires before it
        // seeds. (Seeding does not depend on the wiring; the order is purely so the
        // hint drawers carry the normal model id — wing organization.)
        let backingStorage = corpusStorage?.storage ?? storage
        let formatStorage = params.kind == .locusOnly ? storage : backingStorage
        do {
            let sourceFormatStore = EstateFormatStore(storage: storage)
            let formatStore = EstateFormatStore(storage: formatStorage)
            // The format store is the source for LocusOnly, which is new.
            let formatStorageIsNew = params.kind == .locusOnly || backingIsNew
            if params.kind == .glk && formatStorageIsNew {
                if corpusStorage != nil && !Self.isSameInstance(backingStorage, storage) {
                    try await GeniusLocusKitSchema.openBackingLayout(on: backingStorage)
                } else {
                    try await GeniusLocusKitSchema.openEstateLayout(on: formatStorage)
                }
            }
            if formatStorageIsNew {
                try await formatStorage.open(schema: PreferredWorkerStore.schemaDeclaration)
            } else {
                try await formatStorage.openExisting(schema: PreferredWorkerStore.schemaDeclaration)
            }
            // Every source store owns these declarations, including LocusOnly:
            // fact readers use the format stamp for protocol admission.
            try await storage.open(schema: PreferredWorkerStore.schemaDeclaration)
            try await storage.open(schema: DerivationStore.schemaDeclaration)
            try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
            try await storage.open(schema: WingLexiconStore.payloadSchemaDeclaration)
            try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
            // The estate preferences table (its own kit ID, outside the
            // composite): a new estate is born with it, an existing one gets it
            // from `mootx01 upgrade` or its first preference write.
            try await storage.open(schema: EstatePreferenceTable.schemaDeclaration)
            // A new estate never reads the settings file's values, so no later
            // upgrade imports stale ones into it.
            try await EstatePreferenceTable(storage: storage).markSettingsImported(now: createdAt)
            // A distinct corpus backing store must own the same wing lexicon and
            // canonical fact value payloads.
            if corpusStorage != nil && params.kind != .glk {
                if formatStorageIsNew {
                    try await formatStorage.open(schema: WingLexiconStore.payloadSchemaDeclaration)
                    try await formatStorage.open(schema: FactCanonicalValueStore.schemaDeclaration)
                } else {
                    try await formatStorage.openExisting(schema: WingLexiconStore.payloadSchemaDeclaration)
                    try await formatStorage.openExisting(schema: FactCanonicalValueStore.schemaDeclaration)
                }
            }
            // Current-layout tables are complete; semantic wiring admits the
            // current format and never performs the historical upgrade itself.
            try await sourceFormatStore.stamp(.current, now: createdAt)
            if formatStorageIsNew { try await formatStore.stamp(.current, now: createdAt) }
            // Wire via the shared seam (also called by the serve entry points so a
            // bare-opened served estate gets the same Corpus + VectorStore + encode
            // queue — the semantic recall lanes — without re-stamping
            // the manifest).
            try await wireSubstores(
                for: handle, kind: params.kind,
                backingStorage: backingStorage, embeddingModels: embeddingModels,
                now: createdAt)
        } catch {
            try? await close(handle)
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "sub-store wiring failed for kind '\(params.kind.rawValue)': \(errorText(error))"
            )
        }

        // Step 2c: Seed the seven default wings.
        // Delegates to `seedDefaultWings(for:now:)` — the single seam that owns
        // the idempotent seeding loop. Provision passes the estate's creation
        // instant as `now`; the serve open path calls the same method
        // unconditionally so bare estates
        // opened via `mootx01 serve` receive the same wings without re-stamping
        // the manifest. The method skips wings whose `AI_Charter_Hint` drawer
        // already exists so calling it again on a pre-seeded estate is a safe no-op.
        //
        // The Corpus is wired in step 2b, so each hint drawer is stamped with the
        // corpus's model id. `seedDefaultWings` indexes each hint inline through
        // the encode path (the same transform a `.regular` capture receives at
        // drain), so hints are BM25/vector indexed and fingerprinted before
        // provision returns.
        //
        // Failure policy: wing seeding is part of provision — if seeding fails
        // the estate is considered partially provisioned. The estate is closed
        // and an `underlyingEstateFailure` is thrown so the caller sees the error
        // rather than silently receiving an un-seeded estate.
        do {
            try await seedDefaultWings(for: handle, now: createdAt)
        } catch {
            try? await close(handle)
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "default wing seeding failed: \(errorText(error))"
            )
        }

        // Telemetry: emit provision event.
        // Tagged with estate_id and kind so the moot-mgr dashboard can pivot by
        // estate composition profile. Emitted after wiring succeeds — a failed
        // provision does not emit (the wiring-failure path throws before this point).
        Intellectus.report(.metric(
            name: GLKMetricName.provision,
            value: 1.0,
            tags: ["estate_id": handle.estateUUID.uuidString, "kind": params.kind.rawValue],
            ts: Date().timeIntervalSince1970
        ))

        return handle
    }

    /// Encode a `SyncMode` to the `active_storage_mode` manifest bitmap value.
    ///
    /// The active_storage_mode field is an Int64 bitmap. The mapping here uses
    /// bit 0 = CloudKit, bit 1 = Federation, 0 = None.
    ///
    /// This records the declared intent as a simple integer code:
    ///   0 = None, 1 = CloudKit, 2 = Federation
    private func syncModeToStorageMode(_ syncMode: SyncMode) -> Int64 {
        switch syncMode {
        case .none:       return 0
        case .cloudKit:   return 1
        case .federation: return 2
        }
    }
}

// SQLiteStorage.swift
//
// SQLite backend. One connection per estate, serialized via actor.

import Foundation
import SQLCipher
import PersistenceKit
// The estate file classification (ruling R-43): PersistenceKit sits above
// EstateEncryption, which depends only on the SQLCipher library.
import EstateEncryption
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public final class SQLiteStorage: Storage, Sendable {
    public let configuration: EstateConfiguration

    public let rowStore: any RowStore
    public let blobStore: any BlobStore
    public let auditLog: any AuditLog
    public let observer: any StorageObserver

    /// Dataset store for user-defined tabular data.
    ///
    /// Stored as a `let` here (satisfies the `{ get throws }` protocol
    /// requirement with a non-throwing stored property — valid in Swift because
    /// a non-throwing getter is a sub-type of a throwing one). Initialised with
    /// `backend` so DDL and row operations run on the same actor-serialized
    /// connection as RowStore and BlobStore.
    public let datasetStore: any DatasetStore

    package let backend: SQLiteBackend
    let cacheInvalidator: CacheInvalidator?

    /// See `Storage.encryptionPending`: a full-database key was configured
    /// but the file is still plaintext, so it was opened plaintext.
    public let encryptionPending: Bool

    /// The state of the estate file as `admit(configuration:)` found it, under a
    /// shared lock on the connection this storage keeps. nil on a storage built by
    /// `init(configuration:)`. It records the
    /// state at admission and does not change when `activate()` runs.
    public let admittedFileState: SQLiteEstateFileState?

    /// Builds the storage around an open connection. `openedConfiguration` is the
    /// configuration the connection was opened with (the caller's, or with its
    /// encryption replaced by `.plaintext` when the encryption is pending);
    /// `openPhase` tells the backend which operations the connection accepts yet
    /// (`SQLiteOpenPhase`). Every public open path ends here.
    init(
        openedConfiguration: EstateConfiguration,
        encryptionPending: Bool,
        connection conn: SQLiteConnection,
        admittedFileState: SQLiteEstateFileState?,
        openPhase: SQLiteOpenPhase
    ) {
        self.configuration = openedConfiguration
        self.encryptionPending = encryptionPending
        self.admittedFileState = admittedFileState
        let registry = SQLiteObserverRegistry()
        let backend = SQLiteBackend(
            connection: conn,
            observerRegistry: registry,
            encryptionConfig: openedConfiguration.encryptionConfig,
            openPhase: openPhase
        )
        self.backend = backend
        let baseRowStore = SQLiteRowStore(backend: backend)
        // Wrap in the LRU hot-tier decorator when caching is enabled. The
        // disabled path (the default) is byte-identical to pre-wiring behavior —
        // callers receive an `any RowStore` either way so no call sites change.
        let cacheConfig = openedConfiguration.cacheConfig
        if cacheConfig.enabled {
            let cache = CachingRowStore(backing: baseRowStore, config: cacheConfig)
            self.rowStore = cache
            self.cacheInvalidator = CacheInvalidator(cache: cache, changes: registry.registerAllTables())
        } else {
            self.rowStore = baseRowStore
            self.cacheInvalidator = nil
        }
        self.blobStore = SQLiteBlobStore(backend: backend)
        self.auditLog = SQLiteAuditLog(backend: backend)
        self.observer = SQLiteObserver(registry: registry)
        // Dataset store — same backend actor, no additional connection overhead.
        self.datasetStore = SQLiteDatasetStore(backend: backend)
    }
}

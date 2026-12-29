// PostgreSQLStorage.swift
//
// PostgreSQL backend per the PersistenceKit storage surface.

import Foundation
import SubstrateTypes
import PersistenceKit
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
@preconcurrency import PostgresNIO
import Logging

public final class PostgreSQLStorage: Storage, Sendable {
    /// The schema every PostgreSQL estate's tables live in (ruling R-10).
    /// One database is one estate, as a SQLite estate is one file: the
    /// connection string names the estate, and the schema name carries no
    /// estate ID, so every open of the same database reaches the same data.
    /// `EstateConfiguration.estateID` is not read by this backend.
    public static let estateSchemaName = "moot"
    public static let archiveSchemaName = "moot_archive"
    public static let archiveManifestTableName = "_moot_archive_manifest"

    public let configuration: EstateConfiguration
    let pool: PostgreSQLPool
    package let backend: PostgreSQLBackend
    public let rowStore: any RowStore
    public let blobStore: any BlobStore
    public let auditLog: any AuditLog
    public let observer: any StorageObserver
    let cacheInvalidator: CacheInvalidator?

    public init(configuration: EstateConfiguration) {
        precondition({
            if case .postgresql = configuration.backend { return true }
            return false
        }(), "PostgreSQLStorage requires .postgresql backend configuration")
        self.configuration = configuration

        guard case let .postgresql(cs, ps, ct, it) = configuration.backend else {
            fatalError("unreachable")
        }
        // One database is one estate (R-10): the pool creates the fixed
        // estate schema if absent and pins every connection's search_path
        // to it, with `public` kept on the path so shared extensions resolve.
        let pool = PostgreSQLPool(
            connectionString: cs,
            poolSize: ps,
            connectionTimeout: ct,
            idleTimeout: it,
            estateSchema: Self.estateSchemaName
        )
        self.pool = pool
        let registry = PostgreSQLObserverRegistry()
        let backend = PostgreSQLBackend(
            pool: pool, encryptionConfig: configuration.encryptionConfig, observerRegistry: registry)
        self.backend = backend
        let forms = pool.secretForms
        let baseRowStore = PostgreSQLRedactingRowStore(inner: PostgreSQLRowStore(backend: backend), forms: forms)
        self.observer = PostgreSQLObserver(registry: registry)
        if configuration.cacheConfig.enabled {
            let cache = CachingRowStore(backing: baseRowStore, config: configuration.cacheConfig)
            self.rowStore = cache
            self.cacheInvalidator = CacheInvalidator(cache: cache, changes: registry.registerAllTables())
        } else {
            self.rowStore = baseRowStore
            self.cacheInvalidator = nil
        }
        self.blobStore = PostgreSQLRedactingBlobStore(inner: PostgreSQLBlobStore(backend: backend), forms: forms)
        self.auditLog = PostgreSQLRedactingAuditLog(inner: PostgreSQLAuditLog(backend: backend), forms: forms)
    }
}

// StorageReplicator.swift
//
// Generic full-snapshot replication primitive (§5 of the PersistenceKit
// Estate Replication spec). Implements replicate(from:to:schema:)
// and exposes flush / hydrate conveniences.
//
// CONTRACT:
//   - Schema gate: source and destination must have the same per-kit
//     schemaVersion. No auto-migration.
//   - Atomicity: the entire destination write is wrapped in a serializable
//     transaction. A crash or error mid-flush leaves the destination at its
//     prior consistent state. Blob writes happen INSIDE the same transaction
//     so a crash mid-flush does not leave a partial blob set.
//   - Row snapshot: all rows in schema.tables, including tombstoned rows and
//     rows in append-only tables, are copied verbatim. Generated columns are
//     FILTERED OUT before upsert — the destination backend recomputes them.
//   - Idempotent upsert: conflict key is table.primaryKey, NOT RowHandle.key
//     (which is a random UUID and changes between runs).
//   - Audit copy: _storagekit_audit is NOT in schema.tables; it is copied
//     via a separate auditLog.iterate → appendBatch path. This is load-bearing
//     for downstream matrix rebuild (which consumes the audit log).
//   - Blob copy: _storagekit_blobs is NOT in schema.tables. The BlobStore
//     protocol exposes listKeys() to enumerate all stored keys. The snapshot
//     reads every key from source and writes it to destination inside the same
//     serializable transaction as the row and audit copies. A corrupt or
//     unreadable blob (get returns nil) aborts the entire flush with
//     ReplicationError.storageFailure — fail-loud discipline; no silent skipping.
//   - TypedValue is copied verbatim (no coercion). ISO-8601 TEXT timestamps
//     round-trip through the backend without alteration (schema invariant I-3).
//   - HLC watermark: the max HLC seen across all copied rows' hlc-typed columns
//     and all copied audit events is returned in the ReplicationCursor.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - StorageReplicator

/// Namespace for the generic storage replication primitive.
///
/// `StorageReplicator.replicate(from:to:schema:)` is the core engine — it always
/// performs a full snapshot: all rows, all audit events, all blobs, atomically.
/// `flush(from:into:schema:)` and `hydrate(into:from:schema:)` are thin
/// convenience wrappers that name the direction explicitly.
///
/// For session-oriented incremental replication (observer-driven dirty-set),
/// use `IncrementalReplicationSession` directly.
public enum StorageReplicator {

    // MARK: - Core primitive

    /// Copy the full projected state of `source` into `destination`.
    ///
    /// Always performs a full snapshot: every row in every schema-declared table,
    /// all audit events, and all blobs are copied atomically in a serializable
    /// transaction. The operation is idempotent — a second call with no source
    /// changes adds zero new rows (upsert with ON CONFLICT DO UPDATE runs on
    /// existing rows but does not insert duplicates).
    ///
    /// - Parameters:
    ///   - source: The storage to read from (must be open).
    ///   - destination: The storage to write to (must be open).
    ///   - schema: The schema declaration governing which tables to copy.
    ///     Must be the same schema applied to both backends.
    /// - Returns: A `ReplicationCursor` carrying the HLC watermark and counts.
    /// - Throws: `ReplicationError` if the schema gate fails or a storage
    ///   operation fails.
    public static func replicate(
        from source: any Storage,
        to destination: any Storage,
        schema: SchemaDeclaration
    ) async throws -> ReplicationCursor {
        return try await replicateFull(from: source, to: destination, schema: schema)
    }

    // MARK: - Conveniences

    /// Flush an in-memory storage into a durable storage.
    ///
    /// Equivalent to `replicate(from: inMemory, to: durable, schema: schema)`.
    /// The entire write to `durable` is atomic; a failure leaves `durable` unchanged.
    public static func flush(
        from inMemory: any Storage,
        into durable: any Storage,
        schema: SchemaDeclaration
    ) async throws -> ReplicationCursor {
        try await replicate(from: inMemory, to: durable, schema: schema)
    }

    /// Hydrate a fresh in-memory storage from a durable storage.
    ///
    /// Equivalent to `replicate(from: durable, to: inMemory, schema: schema)`.
    /// Call this on a freshly-opened InMemoryStorage instance.
    public static func hydrate(
        into inMemory: any Storage,
        from durable: any Storage,
        schema: SchemaDeclaration
    ) async throws -> ReplicationCursor {
        try await replicate(from: durable, to: inMemory, schema: schema)
    }
}

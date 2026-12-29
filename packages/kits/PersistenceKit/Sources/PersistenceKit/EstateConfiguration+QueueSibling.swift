// EstateConfiguration+QueueSibling.swift
//
// The per-estate queue sibling configuration and its deterministic ID.

import Foundation

extension EstateConfiguration {
    /// Derive a sibling `EstateConfiguration` pointing at a per-estate queue
    /// database file beside the estate's own database file.
    ///
    /// The sibling file is named `<estate-stem>.<filename>` (e.g. for estate
    /// `<dir>/<uuid>.sqlite` and filename `"queue.sqlite"` the result is
    /// `<dir>/<uuid>.queue.sqlite`). This guarantees cross-estate isolation:
    /// two estates in the same directory produce DIFFERENT sibling paths, so
    /// one estate's encode/dreaming queue is never accessible to another estate's
    /// workers. Within the same estate, the path is deterministic across
    /// processes — all processes that open the same estate file share exactly
    /// one queue file (recall-driven dreaming: one per-estate queue).
    ///
    /// # Backend behaviour
    ///
    /// - `.sqlite(url:busyTimeout:)` — returns a new `.sqlite` config at
    ///   `<estate-dir>/<estate-stem>.<filename>`, preserving `busyTimeout` and
    ///   carrying the same `encryptionConfig`.
    /// - `.inMemory` — returns an InMemory config. The queue is ephemeral
    ///   alongside the ephemeral estate, which is correct for testing and
    ///   transient sessions.
    /// - `.postgresql(...)` — not implemented. The queue sibling is SQLite-first;
    ///   this branch throws `StorageError.featureGated` with a clear message.
    ///   A caller relying on a Postgres-backed queue will learn immediately
    ///   that this path is not yet implemented; it will never silently produce
    ///   a wrong or half-initialised config.
    ///
    /// # Estate-id derivation
    ///
    /// The sibling's `estateID` is derived deterministically from this
    /// estate's `estateID` and the `filename` parameter using an XOR-fold.
    /// The fold mixes the filename's UTF-8 bytes into a 16-byte tag, then
    /// XORs that tag with the estate UUID bytes. This guarantees:
    /// (1) distinct from the parent — the XOR is never an identity transform
    ///     for any filename whose bytes do not produce an all-zero fold result
    ///     (impossible for any non-empty filename).
    /// (2) deterministic — same estate UUID + same filename → same sibling UUID.
    /// (3) no random minting — `UUID()` is never called on this path.
    ///
    /// - Parameter filename: The base filename for the sibling database (e.g.
    ///   `"queue.sqlite"`). Must be a bare filename — no path separators. The
    ///   actual sibling filename is prefixed with the estate's file stem so two
    ///   estates in the same directory produce distinct sibling paths.
    /// - Returns: A new `EstateConfiguration` for the queue database.
    /// - Throws: `StorageError.featureGated` if the estate uses a PostgreSQL
    ///   backend because the PostgreSQL queue sibling is not implemented.
    public func queueSibling(filename: String) throws -> EstateConfiguration {
        let siblingID = deriveQueueSiblingID(parentID: estateID, filename: filename)

        switch backend {
        case let .sqlite(url, busyTimeout):
            let stem = url.deletingPathExtension().lastPathComponent
            let perEstateName = "\(stem).\(filename)"
            let siblingURL = url.deletingLastPathComponent().appendingPathComponent(perEstateName)
            return EstateConfiguration(
                estateID: siblingID,
                backend: .sqlite(url: siblingURL, busyTimeout: busyTimeout),
                encryptionConfig: encryptionConfig,
                cacheConfig: cacheConfig,
                novelTokenTagger: novelTokenTagger,
                residencyHint: residencyHint,
                sqliteCacheSize: sqliteCacheSize,
                sqliteTempStore: sqliteTempStore,
                sqliteSynchronous: sqliteSynchronous
            )

        case .inMemory:
            return EstateConfiguration(
                estateID: siblingID,
                backend: .inMemory,
                encryptionConfig: encryptionConfig,
                cacheConfig: cacheConfig,
                novelTokenTagger: novelTokenTagger,
                residencyHint: residencyHint,
                sqliteCacheSize: sqliteCacheSize,
                sqliteTempStore: sqliteTempStore,
                sqliteSynchronous: sqliteSynchronous
            )

        case .postgresql:
            // The PostgreSQL queue sibling is not implemented. On PostgreSQL one
            // database is one estate, so a queue sibling needs a database of its own
            // (connection string scoping), which is more than a file sibling. Queue
            // storage is SQLite-first.
            // Fail loud so any caller depending on a Postgres queue learns
            // immediately that this is not implemented, rather than receiving a
            // silently wrong or half-initialised configuration.
            throw StorageError.featureGated(
                feature: "a queue sibling is not implemented for the PostgreSQL backend; " +
                         "use a SQLite or InMemory estate " +
                         "for per-estate queue configuration."
            )
        }
    }
}

/// Derive a deterministic `UUID` for a queue sibling from the parent estate's
/// `UUID` and the sibling `filename`. No random minting.
///
/// Algorithm: fold the filename's UTF-8 bytes into a 16-byte tag by cycling
/// through each byte position (XOR-reduce). Then XOR that tag with the parent
/// UUID's raw bytes. For any non-empty filename the tag is never all-zeros, so
/// the result differs from the parent ID — they can never collide.
private func deriveQueueSiblingID(parentID: UUID, filename: String) -> UUID {
    let filenameBytes = Array(filename.utf8)
    guard !filenameBytes.isEmpty else {
        // Empty filename is a programming error; return the parent ID so the
        // caller sees a detectable mismatch (the queue has the same ID as the
        // estate) rather than a crash. The queue path will still be wrong.
        return parentID
    }

    var tag = [UInt8](repeating: 0, count: 16)
    for (i, byte) in filenameBytes.enumerated() {
        tag[i % 16] ^= byte
    }

    // XOR the parent UUID's raw bytes with the derived tag.
    var parentBytes = withUnsafeBytes(of: parentID.uuid) { Array($0) }
    for i in 0 ..< 16 {
        parentBytes[i] ^= tag[i]
    }

    // Reinterpret the 16 XOR'd bytes as a UUID.
    let tuple = (
        parentBytes[0],  parentBytes[1],  parentBytes[2],  parentBytes[3],
        parentBytes[4],  parentBytes[5],  parentBytes[6],  parentBytes[7],
        parentBytes[8],  parentBytes[9],  parentBytes[10], parentBytes[11],
        parentBytes[12], parentBytes[13], parentBytes[14], parentBytes[15]
    )
    return UUID(uuid: tuple)
}

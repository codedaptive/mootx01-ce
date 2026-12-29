// PersistenceKitBackend+Write.swift
//
// The bare-insert write, the transactional batch write, and the extension text both store.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import PersistenceKit

extension PersistenceKitBackend {
    /// The extension JSON text stored in the `extensions` column. Bytes that
    /// are not UTF-8 are refused with `QueueError.writeFailed` and nothing is
    /// written, as PersistenceKit refuses a JSON bind that is not UTF-8
    /// (PERSISTENCEKIT_SPEC B-21); they are never replaced with `"{}"`, which
    /// would drop the job's extensions without a trace (QUEUEKIT_SPEC I-6).
    /// `JSONEncoder` emits UTF-8, so this guards the contract rather than a
    /// path seen in practice.
    static func extensionsText(_ extJSON: Data) throws -> String {
        guard let text = String(data: extJSON, encoding: .utf8) else {
            throw QueueError.writeFailed(underlying: ExtensionsNotUTF8(byteCount: extJSON.count))
        }
        return text
    }

    /// The underlying error of a refused extension text: the encoded bytes are
    /// not UTF-8. Carries the byte count, never the bytes.
    struct ExtensionsNotUTF8: Error, Sendable, Equatable {
        let byteCount: Int
    }

    // MARK: - write (SPEC B-1)

    /// Enqueue one job with a bare insert (SPEC B-1).
    ///
    /// - Throws: `QueueError.invalidIdentifier` for an identifier the queue
    ///   refuses; `QueueError.writeFailed(underlying:)` when the insert fails,
    ///   carrying the StorageError (an undeclared table included, see
    ///   `init(storage:)`), or when the extensions are not UTF-8.
    public func write(_ job: Job) async throws {
        // SPEC § 6: a job the Filesystem backend or the drain lease would
        // refuse is refused here too, before the insert.
        try QueueIdentifier.validateIdentifiers(of: job)
        let extJSON = try WireFormat.encoder.encode(job.extensions)
        let values: [String: TypedValue] = [
            "id": .text(job.id.rawValue),
            "stream_id": .text(job.streamID.rawValue),
            "physical_time": .int(job.submittedAt.physicalTime),
            "logical_count": .int(Int64(job.submittedAt.logicalCount)),
            "node_id": .int(Int64(job.submittedAt.nodeID)),
            "priority": .int(Int64(job.priority)),
            "status": .text("new"),
            "payload": .blob(job.payload),
            "extensions": .text(try Self.extensionsText(extJSON)),
        ]
        do {
            // Bare insert per SPEC B-1 — DO NOT wrap in transaction.
            _ = try await storage.rowStore.insert(
                table: queueKitTableName, values: values)
        } catch {
            // SPEC § 6, Durable write: the bare insert fails. A StorageError
            // is carried as the underlying error, as is anything else the
            // insert throws.
            throw QueueError.writeFailed(underlying: error)
        }
    }

    // MARK: - writeBatch (transactional bulk enqueue)

    /// Enqueue a batch of jobs in ONE transaction instead of N autocommits.
    ///
    /// The default `QueueBackend.writeBatch` loops `write`, one autocommit per
    /// job on SQLite. Wrapping all inserts in a single `.readCommitted`
    /// transaction needs one begin/commit round-trip regardless of batch size.
    ///
    /// Isolation is `.readCommitted` (not `.serializable`): these are bare inserts
    /// into `new` rows and do not interact with the drain's claim predicate (which
    /// flips `new` → `cur`). A claim racing a bulk enqueue partitions cleanly: the
    /// claim's `.serializable` UPDATE only sees rows that were `new` when the
    /// claim began; new rows committed by the enqueue after the claim's snapshot
    /// land in the next drain pass. No phantom-read issue. `write()` is a bare
    /// insert (SPEC B-1); `writeBatch` is a transactional multi-insert
    /// with the same isolation guarantees as N sequential `write()` calls, only cheaper.
    ///
    /// - Throws: `QueueError.writeFailed(underlying:)` carrying the
    ///   StorageError when the transaction or an insert fails (nothing of the
    ///   batch is kept); the QueueErrors of `write` for a refused job, as thrown.
    public func writeBatch(_ jobs: [Job]) async throws -> Int {
        guard !jobs.isEmpty else { return 0 }
        // SPEC § 6, every job before the transaction opens.
        for job in jobs {
            try QueueIdentifier.validateIdentifiers(of: job)
        }
        let count: Int = try await StorageFailure.asWriteFailed {
            try await storage.transaction(isolation: .readCommitted) { txn -> Int in
                var inserted = 0
                for job in jobs {
                    let extJSON = try WireFormat.encoder.encode(job.extensions)
                    let values: [String: TypedValue] = [
                        "id": .text(job.id.rawValue),
                        "stream_id": .text(job.streamID.rawValue),
                        "physical_time": .int(job.submittedAt.physicalTime),
                        "logical_count": .int(Int64(job.submittedAt.logicalCount)),
                        "node_id": .int(Int64(job.submittedAt.nodeID)),
                        "priority": .int(Int64(job.priority)),
                        "status": .text("new"),
                        "payload": .blob(job.payload),
                        "extensions": .text(try Self.extensionsText(extJSON)),
                    ]
                    _ = try await txn.rowStore.insert(
                        table: queueKitTableName, values: values)
                    inserted += 1
                }
                return inserted
            }
        }
        return count
    }
}

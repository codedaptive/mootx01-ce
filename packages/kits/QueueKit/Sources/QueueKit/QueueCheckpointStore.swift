// QueueCheckpointStore.swift
// Kept whole past 150 lines: its members use the private storage, the private static row helpers and the file-private BodyFailure.

import Foundation
import Dispatch
import PersistenceKit
import SubstrateTypes

/// Retained operational checkpoints in the existing queue envelope. A checkpoint
/// is not a runnable job and never counts as successful domain work. Its opaque
/// payload owns that distinction. Keep these records when pruning job receipts.
/// PersistenceKit backends only: fail closed instead of silently losing progress.
///
/// Opening contract (QUEUEKIT_SPEC B-9): the store reads and writes the queue's
/// own table on the queue backend's `Storage` instance, so the QueueKit
/// declaration must be registered on THAT instance before the first read or
/// write: `PersistenceKitBackend.openSchema(on:)` to create the table, or
/// `storage.openExisting(schema: QueueKitSchema.declaration())` to attach where
/// another opener already created it. Declarations are per instance. A row
/// operation (`read`, `compareAndSwap`, `commit`, `delete`, both `payloads`,
/// `payloadsByID`, `hasCheckpoint`) on an instance without it is refused.
/// `acquireDrainLease` (a lease file on SQLite, nothing in memory) and
/// `withDeferredCheckpoints` (the storage's WAL policy around the caller's body)
/// touch no row and are not refused; neither are a `commit` of no writes or a
/// `payloadsByID` of no ids, which return before any row operation.
///
/// Every storage call the store makes surfaces a storage failure, that refusal
/// included, as `QueueError.backendUnavailable(detail:)` carrying the
/// StorageError's description (QUEUEKIT_SPEC § 6); a StorageError from the
/// store's own storage calls never escapes raw. An error thrown by the caller's
/// `withDeferredCheckpoints` body is the caller's and propagates as thrown, a
/// StorageError included. A duplicate key on an absent-expected insert is not
/// a failure: it is a lost race, answered `false`.
public struct QueueCheckpointStore: Sendable {
    private let storage: any Storage
    public var isPersistent: Bool {
        if case .inMemory = storage.configuration.backend { return false }
        return true
    }

    /// A checkpoint store over `queue`'s PersistenceKit storage. Reads and
    /// writes nothing; the opening contract on the type applies to the first
    /// row operation.
    ///
    /// - Throws: `QueueError.backendUnavailable` when `queue` is not backed by
    ///   `PersistenceKitBackend`.
    public init(queue: QueueKit) throws {
        guard let backend = queue.backend as? PersistenceKitBackend else {
            throw QueueError.backendUnavailable(detail: "checkpoints require PersistenceKit")
        }
        storage = backend.storage
    }

    /// Acquires the stream's drain lease; the returned handle heartbeats it for the
    /// lifetime of a bounded work batch. Nil when another live drainer holds it.
    /// Throws `invalidIdentifier` for a stream the lease could not name (SPEC § 6),
    /// so a failed lease write is never reported as another drainer's hold.
    /// Infrastructure clock only; no model or domain policy in QueueKit.
    public func acquireDrainLease(stream: StreamID) throws -> QueueCheckpointLease? {
        try QueueIdentifier.validate(stream: stream)
        switch storage.configuration.backend {
        case .inMemory: return QueueCheckpointLease(nil)
        case .sqlite(let url, _):
            let lease = DrainLease(directory: url.deletingLastPathComponent(),
                stream: stream.rawValue, instanceToken: UUID().uuidString)
            // SPEC I-8: sanctioned infrastructure clock read (lease liveness and heartbeat).
            guard lease.tryAcquire(now: Date()) else { return nil }
            return QueueCheckpointLease(lease)
        default: throw QueueError.backendUnavailable(detail: "checkpoint drain lease unavailable for this backend")
        }
    }

    /// The retained payload of checkpoint `id` of `stream`, or `nil` when absent.
    public func read(id: JobID, stream: StreamID) async throws -> Data? {
        let rows = try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.query(table: queueKitTableName,
                where: Self.predicate(id, stream), orderBy: [], limit: 1, offset: nil)
        }
        guard let row = rows.first else { return nil }
        guard case .blob(let payload) = row["payload"] else {
            throw QueueError.backendUnavailable(detail: "invalid checkpoint payload")
        }
        return payload
    }

    /// Compare-and-swap fences concurrent writers and stale inference results.
    /// `nil` expects absence. The domain owns payload versions and lease expiry.
    @discardableResult
    public func compareAndSwap(
        id: JobID, stream: StreamID, expected: Data?, payload: Data, stamp: HLC
    ) async throws -> Bool {
        // The lost-race catch below runs inside the transaction, before the
        // mapping, so a duplicate key answers `false` and never surfaces.
        try await StorageFailure.asBackendUnavailable {
            try await storage.transaction(isolation: .serializable) { txn in
                let rows = try await txn.rowStore.query(table: queueKitTableName,
                    where: Self.predicate(id, stream), orderBy: [], limit: 1, offset: nil)
                if let row = rows.first {
                    guard case .blob(let previous) = row["payload"], previous == expected else { return false }
                    return try await txn.rowStore.update(table: queueKitTableName,
                        values: ["payload": .blob(payload)], where: Self.predicate(id, stream)) == 1
                }
                guard expected == nil else { return false }
                // A duplicate key here means another writer won the race between
                // this transaction's read and its insert: that is a lost swap, the
                // caller re-reads and tries again. It is not a failure.
                do {
                    _ = try await txn.rowStore.insert(table: queueKitTableName,
                        values: Self.newRow(id, stream, payload: payload, stamp: stamp))
                } catch StorageError.duplicateKey {
                    return false
                }
                return true
            }
        }
    }

    /// Apply every write in one serializable transaction, or none of them.
    /// Each write's precondition is checked first; any mismatch returns
    /// `false` before a row is touched. Then each write lands in order: a
    /// payload replaces or inserts the row, `nil` deletes it. This is what
    /// lets a caller keep one logical record split across many keyed rows
    /// (a summary row fenced by its prior bytes plus unfenced detail rows)
    /// without a reader ever seeing half of a change.
    ///
    /// - Returns: `true` when every write applied; `false` when a
    ///   precondition did not hold (nothing was written). A duplicate key on
    ///   an absent-expected insert is a lost race, also `false`.
    @discardableResult
    public func commit(_ writes: [QueueCheckpointWrite], stamp: HLC) async throws -> Bool {
        guard !writes.isEmpty else { return true }
        // Thrown inside the transaction so the writes already made roll back.
        struct LostRace: Error {}
        // `LostRace` is not a StorageError, so it passes the mapping and is
        // answered `false` below; any other storage failure is mapped.
        do { return try await StorageFailure.asBackendUnavailable { try await storage.transaction(isolation: .serializable) { txn in
            for write in writes {
                guard case .payload(let expected) = write.precondition else { continue }
                let rows = try await txn.rowStore.query(table: queueKitTableName,
                    where: Self.predicate(write.id, write.stream), orderBy: [], limit: 1, offset: nil)
                if let row = rows.first {
                    guard case .blob(let previous) = row["payload"], previous == expected else { return false }
                } else if expected != nil {
                    return false
                }
            }
            for write in writes {
                guard let payload = write.payload else {
                    _ = try await txn.rowStore.delete(table: queueKitTableName,
                        where: Self.predicate(write.id, write.stream))
                    continue
                }
                if try await txn.rowStore.update(table: queueKitTableName, values: ["payload": .blob(payload)],
                    where: Self.predicate(write.id, write.stream)) > 0 { continue }
                do {
                    _ = try await txn.rowStore.insert(table: queueKitTableName,
                        values: Self.newRow(write.id, write.stream, payload: payload, stamp: stamp))
                } catch StorageError.duplicateKey {
                    throw LostRace()
                }
            }
            return true
        } } } catch is LostRace {
            return false
        }
    }

    /// Every retained checkpoint of `stream` whose logical id starts with
    /// `idPrefix`, with its id, read as one primary-key range per key form
    /// (stream-qualified, legacy bare). The cost is the number of matching
    /// rows, not the size of the stream.
    public func payloads(stream: StreamID, idPrefix: String) async throws -> [(id: JobID, payload: Data)] {
        let qualifiedPrefix = Self.checkpointKey(JobID(rawValue: ""), stream)
        // Ranges by id alone, fenced per row, for the reason `payloadsByID` gives.
        let rows = try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.query(table: queueKitTableName,
                where: .or([Self.prefixRange(qualifiedPrefix + idPrefix), Self.prefixRange(idPrefix)]),
                orderBy: [], limit: nil, offset: nil)
        }
        var found: [String: (qualified: Bool, payload: Data)] = [:]
        for row in rows where Self.isCheckpoint(row, of: stream) {
            guard case .text(let rowID) = row["id"], case .blob(let payload) = row["payload"] else {
                throw QueueError.backendUnavailable(detail: "invalid checkpoint payload")
            }
            let qualified = rowID.hasPrefix(qualifiedPrefix)
            let id = qualified ? String(rowID.dropFirst(qualifiedPrefix.count)) : rowID
            if let existing = found[id], existing.qualified || !qualified { continue }
            found[id] = (qualified, payload)
        }
        return found.keys.sorted().map { (id: JobID(rawValue: $0), payload: found[$0]!.payload) }
    }

    /// Run `body` with WAL checkpoints of this store's file deferred to
    /// `walPages` pages (`Storage.withDeferredCheckpoints`): a caller that
    /// commits checkpoints at a steady rate pays one checkpoint per bounded
    /// WAL, not one per commit.
    ///
    /// Reads and writes no row, so it is not refused on an undeclared instance;
    /// only the store's operations inside `body` are.
    ///
    /// - Throws: `body`'s own error, as thrown, a StorageError included (the
    ///   store's operations inside it already map theirs);
    ///   `QueueError.backendUnavailable(detail:)` when the storage fails to
    ///   defer or to restore the checkpoints.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        // Wraps `body`'s error so only the storage's own failure is mapped: a
        // StorageError the caller's body throws stays the caller's.
        do {
            return try await StorageFailure.asBackendUnavailable {
                try await storage.withDeferredCheckpoints(walPages: walPages) {
                    do {
                        return try await body()
                    } catch {
                        throw BodyFailure(error: error)
                    }
                }
            }
        } catch let failure as BodyFailure {
            throw failure.error
        }
    }

    /// Remove one retained checkpoint row, if present. Deleting an already-absent
    /// checkpoint is not an error.
    ///
    /// For a caller that permanently retires the checkpoint's subject (an expunged
    /// or tombstoned source drawer). A retained checkpoint holds domain evidence,
    /// and the fact-extraction debt scan skips tombstoned drawers, so without this
    /// the row would be kept indefinitely with no pass left to revisit it.
    ///
    /// - Returns: `true` if a row was deleted, `false` if none matched.
    @discardableResult
    public func delete(id: JobID, stream: StreamID) async throws -> Bool {
        let deleted = try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.delete(table: queueKitTableName,
                where: Self.predicate(id, stream))
        }
        return deleted > 0
    }

    /// Every retained checkpoint payload of `stream`, in storage order.
    public func payloads(stream: StreamID) async throws -> [Data] {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.query(table: queueKitTableName,
                where: .and([.eq(Self.col("stream_id"), .text(stream.rawValue)),
                             .eq(Self.col("status"), .text("checkpoint"))]),
                orderBy: [], limit: nil, offset: nil)
        }.map { row in
                guard case .blob(let value) = row["payload"] else {
                    throw QueueError.backendUnavailable(detail: "invalid checkpoint payload")
                }
                return value
            }
    }

    /// SQLite's default bound-variable ceiling is 999; the keyed predicate binds
    /// each id twice (stream-qualified key and legacy bare id), so one query
    /// carries at most 450 ids = 900 variables.
    private static let idsPerQuery = 450

    /// Read the retained payloads of the named checkpoints only, by key, in
    /// batched `IN` queries. The cost scales with `ids.count`, not with the
    /// number of checkpoints in the stream, which is what `payloads(stream:)`
    /// costs. Matches the stream-qualified key and the bare id the way
    /// `read(id:stream:)` does.
    ///
    /// - Returns: `(id, payload)` for each requested id that has a row, in
    ///   request order (first occurrence of each id). Absent ids are omitted;
    ///   duplicate request ids are answered once. When a stream-qualified row
    ///   and a bare-id row both exist for one id, the stream-qualified row
    ///   wins.
    public func payloadsByID(stream: StreamID, ids: [JobID]) async throws -> [(id: JobID, payload: Data)] {
        var wanted: [JobID] = [], seenIDs = Set<JobID>()
        for id in ids where seenIDs.insert(id).inserted { wanted.append(id) }
        var found: [JobID: (qualified: Bool, payload: Data)] = [:]
        for start in stride(from: 0, to: wanted.count, by: Self.idsPerQuery) {
            let chunk = Array(wanted[start..<min(start + Self.idsPerQuery, wanted.count)])
            let byRowID = Dictionary(chunk.flatMap { id in
                [(Self.checkpointKey(id, stream), (id, true)), (id.rawValue, (id, false))]
            }, uniquingKeysWith: { first, _ in first })
            // Keyed by id alone: with `stream_id` and `status` in the WHERE,
            // SQLite answers the IN lists by walking the stream's whole
            // (stream_id, status) index range instead of probing the primary
            // key, a cost that grows with the stream. The fence is applied to
            // the returned rows instead (`isCheckpoint`).
            let rows = try await StorageFailure.asBackendUnavailable {
                try await storage.rowStore.query(table: queueKitTableName,
                    where: .or([.in(Self.col("id"), chunk.map { .text(Self.checkpointKey($0, stream)) }),
                                .in(Self.col("id"), chunk.map { .text($0.rawValue) })]),
                    orderBy: [], limit: nil, offset: nil)
            }
            for row in rows where Self.isCheckpoint(row, of: stream) {
                guard case .text(let rowID) = row["id"], let (id, qualified) = byRowID[rowID] else { continue }
                guard case .blob(let payload) = row["payload"] else {
                    throw QueueError.backendUnavailable(detail: "invalid checkpoint payload")
                }
                if let existing = found[id], existing.qualified || !qualified { continue }
                found[id] = (qualified, payload)
            }
        }
        return wanted.compactMap { id in found[id].map { (id: id, payload: $0.payload) } }
    }

    /// Whether the stream holds at least one retained checkpoint whose logical
    /// id starts with `idPrefix`. Matches both the stream-qualified key and the
    /// bare id. Each key form is one primary-key range probe with `limit: 1`
    /// that projects `probeColumns`, so no payload is read; the bare-id probe
    /// runs only when the stream-qualified one finds nothing.
    public func hasCheckpoint(stream: StreamID, idPrefix: String) async throws -> Bool {
        // Both key forms share their id range with rows that are not this
        // stream's checkpoints: bare ids belong to any stream and sit among
        // ordinary jobs, and nothing reserves the `checkpoint:` namespace on
        // enqueue, so an ordinary job or another stream's row can carry an id
        // inside the stream-qualified range too. The first row in either range
        // may therefore not be this stream's checkpoint, so the fence has to be
        // in the WHERE for `limit: 1` to answer. It is written
        // `NOT (column != value)` rather than `column = value` so SQLite cannot
        // answer it from `idx_queuekit_stream`: given the plain equalities, it
        // walks the stream's whole `(stream_id, status)` range to test each
        // entry's id (measured 12 ms on a 200,000-row stream, against under
        // 0.1 ms on the primary-key range). The negated form selects exactly
        // the rows the equality does: a NULL makes both unknown.
        func probe(_ prefix: String) async throws -> Bool {
            let rows = try await StorageFailure.asBackendUnavailable {
                try await storage.rowStore.query(table: queueKitTableName,
                    where: .and([Self.prefixRange(prefix),
                                 .not(.neq(Self.col("stream_id"), .text(stream.rawValue))),
                                 .not(.neq(Self.col("status"), .text("checkpoint")))]),
                    orderBy: [], limit: 1, offset: nil, columns: Self.probeColumns)
            }
            return rows.contains { Self.isCheckpoint($0, of: stream) }
        }
        if try await probe(Self.checkpointKey(JobID(rawValue: idPrefix), stream)) { return true }
        return try await probe(idPrefix)
    }

    /// The columns `hasCheckpoint` reads: the fence (`isCheckpoint`) needs the
    /// stream and the status, and the answer needs nothing else.
    private static let probeColumns = ["stream_id", "status"]

    /// `id >= prefix AND id < prefixUpperBound`: a prefix match that stays a
    /// plain range scan on the primary key (LIKE would need wildcard escaping
    /// for `_` and `%` in ids). The upper bound is the prefix with its last
    /// unicode scalar incremented.
    private static func prefixRange(_ prefix: String) -> StoragePredicate {
        guard let last = prefix.unicodeScalars.last, let next = Unicode.Scalar(last.value + 1) else {
            return .gte(col("id"), .text(prefix))
        }
        var upper = String.UnicodeScalarView(prefix.unicodeScalars.dropLast())
        upper.append(next)
        return .and([.gte(col("id"), .text(prefix)), .lt(col("id"), .text(String(upper)))])
    }

    private static func col(_ name: String) -> Column { Column(table: queueKitTableName, name: name) }

    /// Whether a job-table row is a retained checkpoint of `stream`: the
    /// fence the keyed and prefix reads apply to the rows their id lookup returns.
    private static func isCheckpoint(_ row: StorageRow, of stream: StreamID) -> Bool {
        guard case .text(let rowStream) = row["stream_id"], case .text(let status) = row["status"] else { return false }
        return rowStream == stream.rawValue && status == "checkpoint"
    }

    /// The job-table row of a new retained checkpoint.
    private static func newRow(_ id: JobID, _ stream: StreamID, payload: Data, stamp: HLC) -> [String: TypedValue] {
        [
            "id": .text(checkpointKey(id, stream)), "stream_id": .text(stream.rawValue),
            "physical_time": .int(stamp.physicalTime), "logical_count": .int(Int64(stamp.logicalCount)),
            "node_id": .int(Int64(stamp.nodeID)), "priority": .int(50),
            // A distinct lifecycle value prevents generic done-receipt cleanup
            // from deleting the only copy of resumable domain progress.
            "status": .text("checkpoint"), "payload": .blob(payload),
            "extensions": .text("{\"retainedCheckpoint\":true}"),
        ]
    }
    /// The row key of a checkpoint: stream-qualified, so two streams that use
    /// the same checkpoint id (`state`, `cursor`) never collide on the job
    /// table's primary key. The key format is stored data: changing it would
    /// strand existing checkpoint rows.
    static func checkpointKey(_ id: JobID, _ stream: StreamID) -> String {
        "checkpoint:\(stream.rawValue.utf8.count):\(stream.rawValue):\(id.rawValue)"
    }

    private static func predicate(_ id: JobID, _ stream: StreamID) -> StoragePredicate {
        // A legacy row carries the bare id;
        // its stream and status still fence every read, swap and deletion.
        .and([.or([.eq(col("id"), .text(checkpointKey(id, stream))), .eq(col("id"), .text(id.rawValue))]),
              .eq(col("stream_id"), .text(stream.rawValue)),
              .eq(col("status"), .text("checkpoint"))])
    }
}

/// Carries the error of the caller's body through
/// `QueueCheckpointStore.withDeferredCheckpoints`, past the StorageError
/// mapping, so it is rethrown exactly as the body threw it.
private struct BodyFailure: Error {
    let error: any Error
}

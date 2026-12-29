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

public final class PersistenceKitBackend: QueueBackend, @unchecked Sendable {
    public let storage: any Storage
    public let claimGate: (any QueueClaimGate)?

    public init(storage: any Storage, claimGate: (any QueueClaimGate)? = nil) {
        self.storage = storage
        self.claimGate = claimGate
    }

    /// Declare the QueueKit schema on `storage` (`storage.open(schema:)`),
    /// creating the table and its indices where they are absent. This is the
    /// creating half of the opening contract (see `init(storage:)`); a storage
    /// whose table another opener already created attaches with
    /// `storage.openExisting(schema: QueueKitSchema.declaration())` instead.
    ///
    /// - Throws: `QueueError.backendUnavailable(detail:)` carrying the
    ///   StorageError's description when PersistenceKit refuses the declaration.
    public static func openSchema(on storage: any Storage) async throws {
        try await StorageFailure.asBackendUnavailable {
            try await storage.open(schema: QueueKitSchema.declaration())
        }
    }

    // MARK: - pendingCount (telemetry depth probe)

    /// Count pending jobs (status = "new") across every stream.
    ///
    /// - Throws: `QueueError.backendUnavailable(detail:)` when the read fails,
    ///   never a zero count in its place.
    public func pendingCount() async throws -> Int {
        // COUNT(*) WHERE status = 'new' — single read, no claim. Used by
        // QueueKitTelemetry to snapshot queue depth.
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .eq(Self.col("status"), .text("new")))
        }
    }

    /// Count pending jobs (status = "new") belonging to `stream` only.
    ///
    /// One aggregate over `idx_queuekit_stream (stream_id, status)`; claims nothing.
    public func pendingCount(stream: StreamID) async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .and([
                    .eq(Self.col("status"), .text("new")),
                    .eq(Self.col("stream_id"), .text(stream.rawValue)),
                ]))
        }
    }

    func claim(
        stream: StreamID?, limit: Int
    ) async throws -> [(job: Job, sessionID: SessionID)] {
        guard limit > 0 else { return [] }
        let session = SessionID.mint()
        var guards: [StoragePredicate] = [.eq(Self.col("status"), .text("new"))]
        if let stream {
            guards.append(.eq(Self.col("stream_id"), .text(stream.rawValue)))
        }
        let selection = StoragePredicate.and(guards)
        let claimed = try await storage.transaction(
            isolation: .serializable
        ) { txn -> [(Job, SessionID)] in
            let rows = try await txn.rowStore.query(
                table: queueKitTableName,
                where: selection,
                orderBy: Self.claimKeyOrder,
                limit: limit, offset: nil)
            guard !rows.isEmpty else { return [] }

            let ids: [TypedValue] = rows.compactMap { $0["id"] }
            try await txn.rowStore.updateIn(
                table: queueKitTableName,
                set: [
                    "status": .text("cur"),
                    "session_id": .text(session.rawValue),
                ],
                column: Self.col("id"),
                values: ids,
                extra: .eq(Self.col("status"), .text("new")))

            let won = try await txn.rowStore.queryIn(
                table: queueKitTableName,
                column: Self.col("id"),
                values: ids,
                extra: .eq(Self.col("session_id"), .text(session.rawValue)))
            return try await Self.decodeClaimed(won, session: session, in: txn)
        }
        return claimed.sorted { $0.0.submittedAt < $1.0.submittedAt }
    }

    // MARK: - Claimed-row decode (QUEUEKIT_SPEC I-6, B-6)

    /// Decode the rows a drain just claimed under `session`, inside the
    /// claim's own transaction. A row that decodes is handed out. A row
    /// refused with `decodingFailed` (for example, extensions text that does
    /// not parse) is already claimed, so it is retired in the same
    /// transaction: `status = "done"`, `signal_status = "blocked"`, no
    /// artifacts, its stored values kept as they are (B-6). The
    /// FilesystemBackend reaches the same end by another route: it renames
    /// the file into `done/` and writes neither a signal file nor a status.
    /// If that rename fails, the file stays in `cur/` after an all-streams
    /// claim, or in `new/` on a stream-scoped drain. This row is never
    /// handed out, a second drain does not see it, and `reclaimInFlight`
    /// (which resets only "cur") cannot re-run it.
    /// The drain does not throw for it (§6, Decode), so one bad row never
    /// strands the batch. The refusal is logged through `RefusedJobLog` with
    /// the escaped job id only, never the stored text.
    private static func decodeClaimed(
        _ rows: [StorageRow], session: SessionID, in txn: any StorageTransaction
    ) async throws -> [(Job, SessionID)] {
        var out: [(Job, SessionID)] = []
        out.reserveCapacity(rows.count)
        for row in rows {
            do {
                out.append((try decodeRow(row), session))
            } catch QueueError.decodingFailed {
                try await retireRefused(row, session: session, in: txn)
            }
        }
        return out
    }

    /// Retire one claimed row the drain refused, guarded on the row's stored
    /// `id` value exactly as read (whatever it holds: an empty or non-text id
    /// is retired too, never left to stop the drain or loop through a
    /// reclaim; SQL NULL is matched with IS NULL), this call's session and
    /// `status = "cur"`, so it touches only the rows this claim took.
    private static func retireRefused(
        _ row: StorageRow, session: SessionID, in txn: any StorageTransaction
    ) async throws {
        let stored = row["id"] ?? .null
        let idGuard: StoragePredicate = stored == .null ? .isNull(col("id")) : .eq(col("id"), stored)
        let retired = try await txn.rowStore.update(
            table: queueKitTableName,
            values: [
                "status": .text("done"),
                "signal_status": .text(ObservationStatus.blocked.rawValue),
                "artifacts": .text("[]"),
            ],
            where: .and([
                idGuard,
                .eq(col("session_id"), .text(session.rawValue)),
                .eq(col("status"), .text("cur")),
            ]))
        // The retire reports what it did (B-6, R-68): zero rows means the
        // guard matched nothing and the row is still in "cur", an anomaly
        // logged at fault level and never as retired. The drain still does not
        // hand the row out. The line names the stored id, escaped, never the
        // stored text.
        var textID: String? = nil
        if case .text(let id) = stored { textID = id }
        RefusedJobLog.write(row: textID, retired: retired > 0)
    }

    // MARK: - completeSession (single-pass batch completion)

    /// Complete EVERY in-flight ("cur") job claimed under `session` in one pass,
    /// flipping them to terminal `status`. Returns the number completed.
    ///
    /// The single-pass counterpart to the session-batched `drainAvailable(limit:)`
    /// claim: a drain worker that claimed a whole batch under one session retires
    /// the whole batch with ONE guarded bulk update instead of N per-job `complete`
    /// calls (each an O(N) predicate scan, so O(N²) per batch). Artifacts are empty:
    /// the batch fast path carries none; a job that needs artifacts uses per-job `complete`.
    ///
    /// Inherent (not on `QueueBackend`): called through the concrete PersistenceKit
    /// handle that QueueKit holds. The guard is status="cur", so any job already
    /// completed individually is untouched, as is a claimed job the drain refused as
    /// undecodable (the claim retired it to "done"/"blocked" before handing the batch out).
    @discardableResult
    public func completeSession(
        _ session: SessionID,
        status: ObservationStatus
    ) async throws -> Int {
        guard status.isTerminal else {
            throw QueueError.invalidTerminalStatus(status)
        }
        let artifactsJSON = try WireFormat.encoder.encode([ArtifactRef]())
        let artifactsText = String(data: artifactsJSON, encoding: .utf8) ?? "[]"
        return try await StorageFailure.asBackendUnavailable {
            try await storage.transaction(isolation: .serializable) { txn -> Int in
                try await txn.rowStore.update(
                    table: queueKitTableName,
                    values: [
                        "status": .text("done"),
                        "signal_status": .text(status.rawValue),
                        "artifacts": .text(artifactsText),
                    ],
                    where: .and([
                        .eq(Self.col("session_id"), .text(session.rawValue)),
                        .eq(Self.col("status"), .text("cur")),
                    ]))
            }
        }
    }

    // MARK: - complete (SPEC B-4 / guarded update inside .serializable)

    /// Move one claimed ("cur") job to "done" with its terminal `status` and
    /// `artifacts`, under a `status = "cur"` guard.
    ///
    /// - Throws: `QueueError.invalidTerminalStatus` for a non-terminal status;
    ///   `QueueError.jobNotFound` when no claimed job carries `jobID`;
    ///   `QueueError.backendUnavailable(detail:)` when the update fails.
    public func complete(
        _ jobID: JobID,
        status: ObservationStatus,
        artifacts: [ArtifactRef]
    ) async throws {
        guard status.isTerminal else {
            throw QueueError.invalidTerminalStatus(status)
        }
        let artifactsJSON = try WireFormat.encoder.encode(artifacts)
        let artifactsText = String(
            data: artifactsJSON, encoding: .utf8) ?? "[]"
        let affected = try await StorageFailure.asBackendUnavailable {
            try await storage.transaction(
                isolation: .serializable
            ) { txn -> Int in
                try await txn.rowStore.update(
                    table: queueKitTableName,
                    values: [
                        "status": .text("done"),
                        "signal_status": .text(status.rawValue),
                        "artifacts": .text(artifactsText),
                    ],
                    where: .and([
                        .eq(Self.col("id"), .text(jobID.rawValue)),
                        .eq(Self.col("status"), .text("cur")),
                    ]))
            }
        }
        if affected == 0 {
            throw QueueError.jobNotFound(jobID)
        }
    }

    // MARK: - reclaimInFlight (crash-recovery primitive)

    @discardableResult
    public func reclaimInFlight(stream: StreamID) async throws -> Int {
        try await returnClaimedToNew(where: .eq(Self.col("stream_id"), .text(stream.rawValue)))
    }

    // MARK: - releaseJobs (the drainer's "not now" reply)

    @discardableResult
    public func releaseJobs(_ ids: [JobID]) async throws -> Int {
        let chunkSize = 500
        var released = 0
        var start = 0
        while start < ids.count {
            let chunk = ids[start..<min(start + chunkSize, ids.count)]
            released += try await returnClaimedToNew(
                where: .in(Self.col("id"), chunk.map { .text($0.rawValue) }))
            start += chunkSize
        }
        return released
    }

    // MARK: - inFlight / completed

    public func inFlight() async throws -> [Job] {
        try await listJobs(statuses: ["cur"], streamID: nil)
    }

    /// Count in-flight jobs (status = "cur") across every stream: one SQL
    /// aggregate, no row is read or decoded.
    public func inFlightCount() async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .eq(Self.col("status"), .text("cur")))
        }
    }

    /// Count in-flight jobs (status = "cur") belonging to `stream`: one SQL
    /// aggregate over `idx_queuekit_stream (stream_id, status)`, no row is read
    /// or decoded.
    public func inFlightCount(stream: StreamID) async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .and([
                    .eq(Self.col("status"), .text("cur")),
                    .eq(Self.col("stream_id"), .text(stream.rawValue)),
                ]))
        }
    }

    /// Count outstanding jobs (status "new" or "cur") across every stream in
    /// ONE SQL aggregate, so the count is a single snapshot: a concurrent
    /// `reclaimInFlight` (one UPDATE) or one `releaseJobs` chunk (one UPDATE
    /// per 500 ids) is seen either wholly before or wholly after, never half.
    public func outstandingCount() async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .in(Self.col("status"), [.text("new"), .text("cur")]))
        }
    }

    /// Stream-scoped single-snapshot outstanding count (see
    /// `outstandingCount()`).
    public func outstandingCount(stream: StreamID) async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.count(
                table: queueKitTableName,
                where: .and([
                    .in(Self.col("status"), [.text("new"), .text("cur")]),
                    .eq(Self.col("stream_id"), .text(stream.rawValue)),
                ]))
        }
    }

    public func completed(streamID: StreamID?) async throws -> [Job] {
        try await listJobs(statuses: ["done"], streamID: streamID)
    }

    // MARK: - purgeCompleted (SPEC B-10)

    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int {
        guard limit > 0 else { return 0 }
        return try await StorageFailure.asBackendUnavailable {
            try await storage.transaction(isolation: .serializable) { txn -> Int in
                let ids = try await txn.rowStore.query(
                    table: queueKitTableName,
                    where: .and([
                        .eq(Self.col("status"), .text("done")),
                        .eq(Self.col("stream_id"), .text(stream.rawValue)),
                        .lt(Self.col("physical_time"), .int(EpochMillis.from(cutoff))),
                    ]),
                    orderBy: Self.claimKeyOrder,
                    limit: limit, offset: nil, columns: ["id"]
                ).compactMap { $0["id"] }
                guard !ids.isEmpty else { return 0 }
                return try await txn.rowStore.deleteIn(
                    table: queueKitTableName, column: Self.col("id"), values: ids,
                    extra: .and([
                        .eq(Self.col("status"), .text("done")),
                        .eq(Self.col("stream_id"), .text(stream.rawValue)),
                    ]))
            }
        }
    }

    static func col(_ n: String) -> Column {
        Column(table: queueKitTableName, name: n)
    }
}

// QueueBackend.swift
//
// Per QUEUEKIT_SPEC § 5 (B-1 to B-8). The protocol every backend conforms to.
// The public QueueKit class delegates all operations to its mounted
// backend.

import Foundation
import SubstrateTypes

public protocol QueueBackend: Sendable {
    func write(_ job: Job) async throws

    /// Enqueue many jobs in one pass — the bulk counterpart of `write`, for a bulk
    /// producer (the reindex enqueuing tens of thousands of encode jobs).
    /// FilesystemBackend's per-job `write` fsyncs each file and `new/`; over
    /// a bulk enqueue that serial-fsyncs a full core. The default loops `write`;
    /// FilesystemBackend overrides it to write all files and fsync `new/` ONCE.
    /// SEPARATE from `write`, which keeps per-job streaming durability; only
    /// the bulk caller (jobs reconstructable from the estate via reindex on the
    /// next resume) opts into the batched barrier.
    func writeBatch(_ jobs: [Job]) async throws -> Int

    /// Claim at most `limit` pending jobs (all streams), oldest HLC first, under
    /// one fresh batch session, and return them. A caller that wants everything
    /// calls again until the result is empty; each call is its own transaction,
    /// so a process that stops between calls leaves the unclaimed remainder
    /// `new` and loses at most the one batch it was holding. `limit <= 0`
    /// claims nothing (SPEC B-2).
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)]

    /// Returns the number of jobs currently waiting to be claimed (status = "new"
    /// for PersistenceKitBackend; files in `new/` and `claim/` (a job between
    /// the two claim renames) for FilesystemBackend).
    /// Used by QueueKitTelemetry to compute depth and idle_nonempty.
    func pendingCount() async throws -> Int

    func watch(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws

    func complete(
        _ jobID: JobID,
        status: ObservationStatus,
        artifacts: [ArtifactRef]
    ) async throws

    /// Complete many in-flight jobs in one pass — the batch counterpart of `complete`.
    /// Retires a whole drained batch without the per-job overhead `complete`
    /// pays: FilesystemBackend's per-job `complete` rescans `cur/` to locate each
    /// job's file (O(N²) over a batch) and fsyncs per job. The default loops
    /// `complete`; FilesystemBackend overrides it with one `cur/` scan and a
    /// single batched directory fsync. Completions carry no artifacts — a drain
    /// replies terminal with none. Returns the number completed.
    func completeBatch(
        _ completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws -> Int

    func inFlight() async throws -> [Job]

    func completed(streamID: StreamID?) async throws -> [Job]

    /// Remove at most `limit` done jobs of `stream` submitted before `cutoff`,
    /// oldest submit HLC first, and return the count removed (SPEC B-10).
    /// The default removes nothing for conformers without a done store (R-315).
    func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int

    // MARK: - Stream-scoped drain

    /// Claim at most `limit` pending jobs that belong to `stream`, oldest HLC
    /// first, and return them. Bounded exactly like `drainAvailable(limit:)`.
    ///
    /// Allows multiple consumers (encode, dreaming, signals) to share one
    /// per-estate queue without stealing each other's jobs. The
    /// `(stream_id, status)` index means the predicate is cheap on the PK
    /// backend; the Filesystem backend filters by decoding each `new/` file
    /// and matching `job.streamID`.
    ///
    /// Required, no default: a stream-scoped drain cannot be built on the
    /// all-streams `drainAvailable(limit:)`, which claims every stream's jobs
    /// and would leave the ones it does not return claimed. A conformer that
    /// omits this method fails to compile.
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)]

    /// Count pending jobs (status = "new") belonging to `stream` only.
    ///
    /// Used by the governor / dreaming trigger to ask "is there dreaming work
    /// right now?" without claiming anything. The default delegates to
    /// `pendingCount()` (conservative: may over-count in multi-stream queues;
    /// backends that host only one stream are unaffected).
    func pendingCount(stream: StreamID) async throws -> Int

    /// Count in-flight jobs (status = "cur") across every stream, without
    /// reading or decoding any job row. The count form of `inFlight()`.
    /// PersistenceKitBackend answers with one SQL aggregate; the default
    /// counts `inFlight()`.
    func inFlightCount() async throws -> Int

    /// Count in-flight jobs (status = "cur") belonging to `stream` only, without
    /// reading or decoding any job row. The in-flight counterpart of
    /// `pendingCount(stream:)`: PersistenceKitBackend answers with one SQL
    /// aggregate over `idx_queuekit_stream (stream_id, status)`; the default
    /// filters `inFlight()` by stream.
    func inFlightCount(stream: StreamID) async throws -> Int

    /// Count every outstanding job (status "new" or "cur") across every
    /// stream, read as one count (see the default in QueueBackend+Defaults.swift for the ordering and
    /// backward-move caveat). The await-empty latch polls this, not
    /// `pendingCount() + inFlightCount()`: a reclaim ("cur" → "new") landing
    /// between two separate reads makes both read zero and the latch return
    /// with the work still queued. PersistenceKitBackend answers with one SQL
    /// aggregate.
    func outstandingCount() async throws -> Int

    /// Count the outstanding jobs ("new" or "cur") belonging to `stream`, read
    /// as one count (same default ordering and caveat as `outstandingCount()`).
    /// PersistenceKitBackend answers with one aggregate over
    /// `idx_queuekit_stream (stream_id, status)`.
    func outstandingCount(stream: StreamID) async throws -> Int

    /// The greatest `submittedAt` among `stream`'s pending jobs ("new", and on
    /// FilesystemBackend `claim/` between the two claim renames) and in-flight
    /// jobs ("cur"); nil when the stream has none. A plain read: it moves,
    /// claims and locks no job, writes nothing, and reads neither completed
    /// jobs nor other streams. A caller reopening a queue seeds its HLC
    /// generator from it so new stamps sort after every job still queued in
    /// that stream.
    /// The default throws `backendUnavailable` (see
    /// QueueBackend+NewestSubmittedAt.swift); FilesystemBackend and
    /// PersistenceKitBackend answer it.
    func newestSubmittedAt(stream: StreamID) async throws -> HLC?

    func release(_ jobID: JobID, session: SessionID) async throws
}

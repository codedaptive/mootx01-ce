// QueueKit+Reply.swift
//
// The reply operations: one job, a whole session, or a batch of jobs.

import Foundation

extension QueueKit {
    public func reply(
        to jobID: JobID,
        status: ObservationStatus,
        artifacts: [ArtifactRef]
    ) async throws {
        guard status.isTerminal else {
            throw QueueError.invalidTerminalStatus(status)
        }
        try await backend.complete(
            jobID, status: status, artifacts: artifacts)
    }

    /// Complete every in-flight job claimed under `session` in one pass — the
    /// batch counterpart of `reply(to:status:)`. Returns the number completed. A drain
    /// worker that claimed a whole batch under one session (single-pass claim)
    /// retires the batch with one backend update instead of N per-job replies
    /// (each an O(N) scan → O(N²) per batch). Returns 0 for a backend without the
    /// fast path; the caller then falls back to per-job `reply`.
    @discardableResult
    public func reply(
        session: SessionID,
        status: ObservationStatus
    ) async throws -> Int {
        guard status.isTerminal else {
            throw QueueError.invalidTerminalStatus(status)
        }
        // Only the PersistenceKit backend (the encode-drain backend) carries the
        // single-pass batch completion; other backends fall back to per-job.
        if let pk = backend as? PersistenceKitBackend {
            return try await pk.completeSession(session, status: status)
        }
        return 0
    }

    /// Complete a batch of jobs by id in one pass — the job-list counterpart of
    /// `reply(session:status:)`. Routes to the backend's `completeBatch`, which
    /// for the filesystem backend collapses the per-job `cur/` scan + per-job
    /// fsync into one scan and one durability barrier. Returns the number
    /// completed. Used by the corpus drain to retire a drained batch on backends
    /// (FilesystemBackend) that have no session fast path.
    @discardableResult
    public func reply(
        batch completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws -> Int {
        try await backend.completeBatch(completions)
    }
}

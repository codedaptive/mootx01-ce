// QueueBackend+Batch.swift
//
// Default bodies of QueueBackend's batch write and batch completion.

import Foundation

public extension QueueBackend {
    /// Default batch enqueue: loop `write`. Correct for every backend;
    /// FilesystemBackend overrides for the one-fsync bulk path.
    func writeBatch(_ jobs: [Job]) async throws -> Int {
        var written = 0
        for job in jobs {
            try await write(job)
            written += 1
        }
        return written
    }

    /// Default batch completion: loop `complete`. Correct for every backend
    /// (PersistenceKit has no directory to scan); FilesystemBackend overrides
    /// for the cheap one-scan/one-fsync path.
    func completeBatch(
        _ completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws -> Int {
        var completed = 0
        for c in completions {
            try await complete(c.jobID, status: c.status, artifacts: [])
            completed += 1
        }
        return completed
    }
}

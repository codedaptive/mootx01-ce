// QueueBackend+Defaults.swift
//
// Default bodies of QueueBackend's purge and count requirements.

import Foundation

public extension QueueBackend {
    /// Remove nothing and return zero: a conformer without its own done store
    /// has no completed jobs to purge (R-315).
    func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int {
        0
    }

    /// Default stream-scoped pending count: delegates to the all-streams count.
    /// Safe for single-stream backends; PersistenceKitBackend and
    /// FilesystemBackend override with an exact per-stream count.
    func pendingCount(stream: StreamID) async throws -> Int {
        try await pendingCount()
    }

    /// Default in-flight count: counts the `inFlight()` listing. Backends with
    /// an aggregate query (PersistenceKitBackend) override it so a depth probe
    /// reads no job rows.
    func inFlightCount() async throws -> Int {
        try await inFlight().count
    }

    /// Default stream-scoped in-flight count: filters the `inFlight()` listing
    /// by stream. Exact for every backend (each job carries its `streamID`);
    /// PersistenceKitBackend overrides it with an aggregate query.
    func inFlightCount(stream: StreamID) async throws -> Int {
        try await inFlight().filter { $0.streamID == stream }.count
    }

    /// Default outstanding count: the pending read, THEN the in-flight read.
    /// In that order a job moving forward between the reads ("new" → "cur",
    /// or "cur" → "done") is counted at most twice, never missed, so the
    /// latch cannot return early on forward progress. It is NOT a snapshot
    /// against a backward move ("cur" → "new"); a backend whose reclaim or
    /// release can run concurrently with a poll overrides this with a single
    /// read, as PersistenceKitBackend does. FilesystemBackend reclaims only at
    /// mount, before any poll.
    func outstandingCount() async throws -> Int {
        let pending = try await pendingCount()
        return pending + (try await inFlightCount())
    }

    /// Stream-scoped default, same ordering and caveat as `outstandingCount()`.
    func outstandingCount(stream: StreamID) async throws -> Int {
        let pending = try await pendingCount(stream: stream)
        return pending + (try await inFlightCount(stream: stream))
    }
}

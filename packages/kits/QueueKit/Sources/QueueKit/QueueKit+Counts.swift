// QueueKit+Counts.swift
//
// The in-flight listing and the pending, in-flight and outstanding counts.

import Foundation

extension QueueKit {
    public func inFlight() async throws -> [Job] {
        try await backend.inFlight()
    }

    /// The number of jobs in the queue's pending frontier (`new/`, plus
    /// `claim/` mid-claim on the Filesystem backend) — submitted but not yet
    /// claimed by a consumer. Public passthrough to the backend's
    /// `pendingCount()`, mirroring the public `inFlight()` probe so a status
    /// reader can observe queue depth without claiming or draining. Together,
    /// `pendingCount() + inFlightCount()` is the total outstanding work a
    /// drain has left to do; `outstandingCount()` reads that total (one SQL
    /// snapshot on PersistenceKitBackend; two ordered reads on FilesystemBackend,
    /// see the `QueueBackend.outstandingCount()` default).
    public func pendingCount() async throws -> Int {
        try await backend.pendingCount()
    }

    /// Count pending jobs belonging to `stream` only.
    ///
    /// Routes to the backend's `pendingCount(stream:)`. PersistenceKitBackend
    /// uses the `(stream_id, status)` index; FilesystemBackend scans `new/` and
    /// `claim/` and decodes each file. Non-claiming: no file or row moves.
    public func pendingCount(stream: StreamID) async throws -> Int {
        try await backend.pendingCount(stream: stream)
    }

    /// The number of in-flight (claimed, not yet completed) jobs, across every
    /// stream. Counts without reading job rows; prefer it to
    /// `inFlight().count`.
    public func inFlightCount() async throws -> Int {
        try await backend.inFlightCount()
    }

    /// The number of in-flight jobs belonging to `stream` only. Routes to the
    /// backend's aggregate count (PersistenceKitBackend: one indexed SQL
    /// `COUNT`), so a depth probe polled in a loop never decodes job rows.
    public func inFlightCount(stream: StreamID) async throws -> Int {
        try await backend.inFlightCount(stream: stream)
    }

    /// Every outstanding job ("new" or "cur") across every stream. One snapshot
    /// on PersistenceKitBackend; on FilesystemBackend pending then in-flight,
    /// two ordered reads (see the `QueueBackend.outstandingCount()` default for
    /// what that guarantees). The await-empty latch polls this.
    public func outstandingCount() async throws -> Int {
        try await backend.outstandingCount()
    }

    /// The outstanding jobs of `stream`. Same snapshot caveat as
    /// `outstandingCount()`: one snapshot on PersistenceKitBackend, two ordered
    /// reads on FilesystemBackend.
    public func outstandingCount(stream: StreamID) async throws -> Int {
        try await backend.outstandingCount(stream: stream)
    }
}

// QueueKit+Recovery.swift
//
// Stream-scoped reclaim, live jobs and release, passed to PersistenceKitBackend.

import Foundation

extension QueueKit {
    /// Reset every in-flight ("cur") job for `stream` back to "new", so the
    /// next `drain(stream:limit:)` re-claims and re-drives them. Returns the count reclaimed.
    ///
    /// Gate: call this ONLY when `DrainLease.tryAcquire` SUCCEEDED for `stream`.
    /// That succeeds when the lease is absent, expired (heartbeat older than the
    /// TTL, 15 s by default), held by an exited process, or already held by this
    /// drainer (the same owner token). Every "cur" row for this stream therefore
    /// belongs to a drainer that is gone or has stopped heartbeating, or to this
    /// drainer, whose own in-flight jobs go back to "new". It never takes a "cur"
    /// job from under another drainer that keeps its lease fresh.
    ///
    /// Only the `PersistenceKitBackend` carries this stream-scoped reclaim. The
    /// `FilesystemBackend`'s "cur/" directory is stream-unscoped (there is only
    /// one drainer per maildir), so its reclaim is the all-streams
    /// `reclaimInFlight()` the mounting caller runs at mount time. Returns 0 on
    /// a backend without the stream-scoped reclaim.
    @discardableResult
    public func reclaimInFlight(stream: StreamID) async throws -> Int {
        // Only the PersistenceKit backend (the shared per-estate queue.sqlite drainer)
        // scopes its "cur" state by stream. The FilesystemBackend's reclaimInFlight()
        // is called directly at mount time and is not stream-scoped; callers of this
        // method are SQLite-estate drainers.
        if let pk = backend as? PersistenceKitBackend {
            return try await pk.reclaimInFlight(stream: stream)
        }
        return 0
    }

    /// Every pending ("new") and claimed ("cur") job of `stream`: the jobs that
    /// still owe work. Non-claiming. Only the `PersistenceKitBackend` (the
    /// shared per-estate queue.sqlite and the in-memory queue) carries this;
    /// other backends return an empty list.
    public func liveJobs(stream: StreamID) async throws -> [Job] {
        if let pk = backend as? PersistenceKitBackend {
            return try await pk.liveJobs(stream: stream)
        }
        return []
    }

    /// Return the named claimed jobs to the pending frontier so a later drain
    /// claims them again — the drainer's "not now" reply for work that could
    /// not be attempted for a transient reason. Only jobs still in flight are
    /// moved; completed jobs are untouched. Returns the number moved.
    ///
    /// Only the `PersistenceKitBackend` carries this (the shared per-estate
    /// queue.sqlite and the in-memory queue); other backends return 0.
    @discardableResult
    public func releaseJobs(_ ids: [JobID]) async throws -> Int {
        if let pk = backend as? PersistenceKitBackend {
            return try await pk.releaseJobs(ids)
        }
        return 0
    }
}

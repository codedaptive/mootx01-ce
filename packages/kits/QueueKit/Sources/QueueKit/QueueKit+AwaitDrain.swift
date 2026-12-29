// QueueKit+AwaitDrain.swift
//
// The await-empty latch, all streams and per stream.

import Foundation

extension QueueKit {
    // MARK: - awaitDrain (await-empty latch)

    /// Block until the queue has no pending and no in-flight work, then return.
    ///
    /// "Empty" means `outstandingCount() == 0`: nothing
    /// waiting to be claimed (`new/`, or `claim/` mid-claim) and nothing
    /// claimed-but-not-yet-replied (`cur/`). A job is only off both
    /// frontiers once a consumer has drained it and called `reply(...)`, which
    /// moves it to `done/`. So this latch returns only after every enqueued
    /// encode job has been fully processed by the drain worker — the signal a
    /// bulk caller (importer, gauntlet, acceptance test) needs to know encoding
    /// finished before it issues a recall.
    ///
    /// Returns PROMPTLY when the queue is already empty: the first poll reads
    /// zero and returns without sleeping. It does not hang on
    /// an empty queue.
    ///
    /// Polling, not a push latch: the maildir backend has no native completion
    /// event, so this polls `outstandingCount()` (pending plus in-flight) on a
    /// fixed cadence. Whether each poll is a single snapshot depends on the
    /// backend; see the `QueueBackend.outstandingCount()` default. The drain worker runs concurrently; each
    /// poll re-reads the live count, so progress made between polls is
    /// observed on the next tick.
    ///
    /// PROGRESS-BASED deadline, not a total monotonic-clock cap: the timeout resets
    /// every time the outstanding count (pending + in-flight) drops below its
    /// lowest observed value. A slow-but-progressing drain (for example, CPU-bound
    /// encode workers under heavy core contention) therefore never
    /// false-times-out; a genuinely stuck worker (no frontier movement for
    /// `timeout`) still fails fast. Tracking the LOWEST observed outstanding —
    /// not the last — means concurrent enqueues (which raise the count) cannot
    /// extend the deadline; only real completions do.
    ///
    /// - Parameters:
    ///   - pollInterval: Sleep between frontier polls. Defaults to 20 ms — short
    ///     enough that the latch releases promptly after the last `reply`, long
    ///     enough that the poll loop does not spin a core.
    ///   - timeout: Upper bound on the wait WITHOUT observed progress. Defaults
    ///     to 30 s. If the outstanding count has neither cleared nor decreased
    ///     for this long, throws `QueueError.drainTimeout` rather than blocking
    ///     forever — a stuck or crashed drain worker surfaces as an error,
    ///     never a hang.
    /// - Throws: `QueueError.drainTimeout` if the queue makes no progress
    ///   within `timeout`; any backend error from the frontier probes; or
    ///   `CancellationError` if the task is cancelled while sleeping.
    public func awaitDrain(
        pollInterval: Duration = .milliseconds(20),
        timeout: Duration = .seconds(30)
    ) async throws {
        // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
        var deadline = ContinuousClock.now.advanced(by: timeout)
        var lowestOutstanding = Int.max
        while true {
            // Re-read the outstanding count each iteration so concurrent
            // drain-worker progress (a job moving new/ → cur/ → done/) is
            // observed live. On PersistenceKitBackend this is one SQL aggregate,
            // so a reclaim ("cur" → "new") cannot fall between two reads and zero
            // both. On FilesystemBackend it is pending then in-flight (the
            // QueueBackend.outstandingCount() default): a forward move is never
            // missed, and that backend reclaims only at mount, so a backward move
            // cannot happen during a poll.
            let outstanding = try await backend.outstandingCount()
            if outstanding == 0 {
                return
            }
            if outstanding < lowestOutstanding {
                // Progress: a job left the frontiers since the last low-water
                // mark. Reset the no-progress deadline (see doc comment).
                lowestOutstanding = outstanding
                // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
                deadline = ContinuousClock.now.advanced(by: timeout)
            }
            // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
            if ContinuousClock.now >= deadline {
                // The split is for the error message only. The decision above
                // was made on the outstanding count. These two depth reads are
                // taken fresh now, and if either fails its backend error is
                // thrown instead of drainTimeout.
                throw QueueError.drainTimeout(
                    pending: try await backend.pendingCount(),
                    inFlight: try await backend.inFlightCount())
            }
            try await Task.sleep(for: pollInterval)
        }
    }

    /// Block until `stream` has no pending and no in-flight work, then return.
    ///
    /// Stream-scoped counterpart of `awaitDrain`. On the
    /// shared per-estate `queue.sqlite` a single drainer (e.g. the encode pump)
    /// processes only its own stream; the global `awaitDrain` would wait on
    /// OTHER streams' jobs (e.g. `dreaming` enqueued on recall) that this
    /// drainer never claims, and throw `drainTimeout` once they stop moving.
    /// The barrier must therefore be stream-scoped, exactly as
    /// `drain(stream:limit:)` scopes the claim. Polls
    /// `outstandingCount(stream:)`, this stream's pending plus in-flight (one
    /// snapshot on PersistenceKitBackend, two ordered reads on FilesystemBackend;
    /// see the global overload). Every job carries `streamID`, so the count is
    /// exact.
    ///
    /// PROGRESS-BASED deadline, exactly as the global `awaitDrain`: `timeout`
    /// bounds the wait WITHOUT observed progress (the stream's outstanding
    /// count dropping below its lowest observed value), not the total wait —
    /// see the global overload's doc comment for the rationale.
    public func awaitDrain(
        stream: StreamID,
        pollInterval: Duration = .milliseconds(20),
        timeout: Duration = .seconds(30)
    ) async throws {
        // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
        var deadline = ContinuousClock.now.advanced(by: timeout)
        var lowestOutstanding = Int.max
        while true {
            // Re-read each iteration; count only THIS stream (snapshot caveat
            // as in the global overload).
            let outstanding = try await backend.outstandingCount(stream: stream)
            if outstanding == 0 {
                return
            }
            if outstanding < lowestOutstanding {
                // Progress: a job left this stream's frontiers. Reset the
                // no-progress deadline (see the global overload's doc comment).
                lowestOutstanding = outstanding
                // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
                deadline = ContinuousClock.now.advanced(by: timeout)
            }
            // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
            if ContinuousClock.now >= deadline {
                // The split is for the error message only (see the global
                // overload).
                throw QueueError.drainTimeout(
                    pending: try await backend.pendingCount(stream: stream),
                    inFlight: try await backend.inFlightCount(stream: stream))
            }
            try await Task.sleep(for: pollInterval)
        }
    }
}

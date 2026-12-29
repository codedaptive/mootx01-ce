// CorpusContentEngine+QueueConstants.swift
//
// The encode stream id, retry and claim budgets, and the busy backoff of
// the content drain (overview: CorpusContentEngine+QueueDrainPass.swift).

import QueueKit

public extension CorpusContentEngine {

    /// The encode stream id. One estate has one encode drainer, whichever
    /// engine generation opens it.
    static var encodeStreamID: StreamID { StreamID(rawValue: "encode") }

    /// Retry budget for a content index job that fails for a reason other than
    /// a busy store. A busy store never spends this budget (see `isStoreBusy`).
    static let contentIngestMaxAttempts = 3

    /// Most jobs one drain pass claims. The worker repeats passes while work
    /// remains, so the whole backlog is still handled, but each pass commits
    /// its index batch before the next claim: progress becomes visible every
    /// pass, a stopped process loses at most this many in-flight jobs (they are
    /// reclaimed and re-indexed idempotently), and memory holds one pass of
    /// jobs rather than the whole backlog (a 1.2M-drawer import queues
    /// 700k+ jobs at once). 2,048 keeps the per-pass fixed cost (batch commit,
    /// resident-index handling) small against the per-job work. Tests may
    /// lower it through `contentDrainClaimLimitForTests`.
    static let contentDrainClaimLimit = 2048

    /// First pause after a drain pass met a busy store. 50 ms is long enough
    /// for a writer's current statement to finish (SQLite's own busy handler
    /// has already waited the connection's busy timeout inside the pass, so
    /// this pause is on top of that wait) and short enough that a one-off
    /// collision costs almost nothing.
    static let contentDrainBusyBackoffInitial: Duration = .milliseconds(50)

    /// Ceiling of the busy backoff. The pause doubles on every consecutive
    /// busy pass (50, 100, 200, ... ms) and stops at 2 s: a writer that holds
    /// the lock for whole seconds (a large import batch) is polled twice a
    /// second at most, while a drain that has been waiting a long time still
    /// resumes within 2 s of the lock clearing.
    static let contentDrainBusyBackoffMax: Duration = .seconds(2)

    /// The pause after a busy pass, given the pause used after the previous
    /// consecutive busy pass (nil for the first). Doubles up to
    /// `contentDrainBusyBackoffMax`; the worker resets to nil on any pass that
    /// meets no busy store.
    static func nextBusyBackoff(after previous: Duration?) -> Duration {
        guard let previous else { return contentDrainBusyBackoffInitial }
        return min(previous * 2, contentDrainBusyBackoffMax)
    }
}

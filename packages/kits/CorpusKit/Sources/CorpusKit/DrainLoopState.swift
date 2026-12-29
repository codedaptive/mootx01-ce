// DrainLoopState.swift
//
// The drain worker's bookkeeping between passes.

import Foundation
import QueueKit

/// The bookkeeping a drain worker carries between passes. The loop itself
/// lives in the worker task, which resolves its corpus or engine afresh for
/// every pass and holds no reference in between; the state travels through
/// the pass call instead of living on the actor.
struct DrainLoopState: Sendable {
    var pendingPublish = false
    var settleOwedAt: Date? = nil
    /// Single-drainer lease bookkeeping: the instant of our last confirmed
    /// hold. The heartbeat is refreshed at most every `heartbeatInterval` while
    /// holding (not on every 15 ms pass) to avoid needless lease-file writes;
    /// the interval is well inside the lease TTL so the hold never lapses. No
    /// lease (in-memory estate) → always drain.
    var heldLeaseAt: Date? = nil
    /// The pause used after the previous consecutive busy pass of the content
    /// drain; nil while the store is not busy, so the next busy pass starts at
    /// the short pause. Unused by the legacy Corpus drain.
    var busyBackoff: Duration? = nil
    /// Crash-recovery rule shared by the three drain passes: stale "cur" jobs
    /// are reclaimed every time this drainer ENTERS the holding state, not once
    /// per process. Entering means `tryAcquire` succeeded while `heldLeaseAt`
    /// is nil (first pass, or a standby that just took over) or older than the
    /// lease TTL (our own hold lapsed, so another process may have held the
    /// lease in between). A successful `tryAcquire` proves no other drainer
    /// holds a fresh lease, so every "cur" row for the stream is an orphan of a
    /// holder that is gone; at the start of a pass none of OUR claims are in
    /// flight, so the sweep cannot touch live work. Re-entry matters because a
    /// peer that held the lease while we stood by may have claimed jobs and
    /// been killed before we took over.
    static func enteredHolding(_ state: DrainLoopState, now: Date) -> Bool {
        guard let held = state.heldLeaseAt else { return true }
        return now.timeIntervalSince(held) > DrainLease.defaultTTL
    }
}

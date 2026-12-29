// DrainOwedSweep.swift
//
// The sweep `mootx01 drain` runs before it polls the encode queue: drawers
// with neither index state nor an encode job are owed work the queue depth
// does not show, so the finisher queues them. The sweep waits for each small
// delta's drain under a budget, so a wedged encode drain ends it with a
// warning instead of holding the finisher. Both ports print the same lines in
// the same order, a failed owed-count lookup included: the warning carries
// the error's description, and an estate that closed under the sweep prints
// the closed-estate line (ClosedEstateLine) instead.

import Foundation

/// The drain finisher's owed-drawer sweep, from the owed count to the queued
/// count.
///
/// `kit.encodeUnqueuedOwed` counts the drawers no job covers; nothing more
/// happens when it is zero. Otherwise the count is logged, then
/// `kit.reindexMissing` queues them without a retrain tail, over every
/// drawer, with `encodeWaitCap` as its drain-wait budget, and the queued
/// count is logged. An error from either call ends the sweep. For
/// `GeniusLocusKitError.estateNotOpen` it logs the closed-estate line and
/// returns true, so the finisher skips its remaining estate steps; any other
/// error (a spent budget's `CorpusKitError.drainTimeout` included) logs the
/// warning and returns false, and the finisher continues.
enum DrainOwedSweep {
    /// The cap on each of the drain's encode waits: the sweep's drain wait and
    /// the poll for the encode queue to settle. One hour, so a wedged encode
    /// drain can never hang the sweep or the queue poll forever.
    static let encodeWaitCap: Duration = .seconds(3600)

    @discardableResult
    static func run<Kit: DrainOwedReindexing>(
        kit: Kit, handle: Kit.Handle, now: Date, log: (String) -> Void
    ) async -> Bool {
        do {
            let unqueued = try await kit.encodeUnqueuedOwed(handle)
            guard unqueued > 0 else { return false }
            log("mootx01 drain: \(unqueued) drawer(s) have no index and no encode job — queueing them")
            let queued = try await kit.reindexMissing(
                handle: handle, now: now, retrainTail: false, among: nil, drainWaitBudget: encodeWaitCap)
            log("mootx01 drain: queued \(queued) drawer(s) for encode")
            return false
        } catch {
            if let closed = ClosedEstateLine.line(command: "drain", step: "queueing unindexed drawers", error: error) {
                log(closed)
                return true
            }
            log("mootx01 drain warning: queueing unindexed drawers failed: \(error) — continuing")
            return false
        }
    }
}

// DrainOwedReindexing.swift
//
// The two GeniusLocusKit operations the drain's owed-drawer sweep uses
// (DrainOwedSweep): the count of drawers no job covers, and the reindex that
// queues them. The sweep calls them itself, so it hands GLK the drain-wait
// budget with no closure between them; GeniusLocusKit conforms with its own
// methods (GeniusLocusKit+DrainOwedReindexing).

import Foundation

/// The owed count and the reindex the drain's owed-drawer sweep calls.
protocol DrainOwedReindexing: Actor {
    associatedtype Handle: Sendable

    /// The drawers with neither index state nor an encode job.
    func encodeUnqueuedOwed(_ handle: Handle) async throws -> Int

    /// Queue the drawers with no index for encode, waiting for each small
    /// delta's drain until `drainWaitBudget` is spent (nil: no bound); the
    /// budget is checked between waits, so the last wait can outlast it. The
    /// number queued.
    func reindexMissing(
        handle: Handle, now: Date, retrainTail: Bool, among: Set<String>?, drainWaitBudget: Duration?
    ) async throws -> Int
}

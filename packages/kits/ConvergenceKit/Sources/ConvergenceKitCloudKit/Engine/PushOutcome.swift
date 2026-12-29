// PushOutcome.swift
//
// The classified outcome of one modifyRecords call, built by
// PushResults.process (PushResults.swift) and applied to the outbox by PushCycle.

import Foundation

/// The classified outcome of one modifyRecords call.
public struct PushOutcome: Sendable {
    /// Entry IDs whose records were accepted by CloudKit. PushCycle calls
    /// OutboxStore.confirm(ids:from:) to remove these from the outbox.
    public let confirmedIDs: [UUID]

    /// Entry IDs whose records failed with a retryable, conflict, or reclaim
    /// error. PushCycle calls OutboxStore.incrementRetryCount(id:from:) for
    /// each. The entries stay in the outbox for the next push cycle.
    public let retryIDs: [UUID]

    /// Entry IDs whose records failed permanently (quota or size exceeded).
    /// PushCycle calls OutboxStore.park(id:from:) for each. The entries stay
    /// in the outbox for diagnostics but are excluded from future push batches.
    public let parkedIDs: [UUID]

    /// If any per-record error requires a reclaim action (zone re-creation or
    /// token reset), this is set to the first such ReclaimKind encountered.
    /// PushCycle logs it and does not execute the reclaim. Nil when every
    /// failure was retryable, a conflict, or permanent.
    public let reclaimNeeded: ReclaimKind?

    /// Largest usable per-record retry-after hint, in milliseconds, capped at
    /// the idle poll interval. Nil when no mapped retryable failure has a usable
    /// hint (NaN, zero and negative hints are ignored).
    public let retryAfterFloorMs: Int64?

    /// Records accepted on this call; equal to confirmedIDs.count. PushCycle
    /// uses it for the `pushed` count in SyncReceipt, so the receipt counts
    /// only truly accepted records (B-2).
    public var pushedCount: Int { confirmedIDs.count }
}

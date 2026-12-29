// GeniusLocusKit+encodeUnqueuedOwed.swift
//
// The encode lane's unqueued-owed count and its status cache (the drains: GeniusLocusKit+drainStatuses.swift).

import CorpusKit
import Foundation
import LocusKit
import SubstrateML

extension GeniusLocusKit {
    /// How many drawers are owed an index that neither index state nor a queue
    /// job covers: the visible, non-empty drawers, minus the content the
    /// Corpus has indexed, minus the jobs still pending or claimed, minus the
    /// records the drain gave up on (`ingestBlockedOwed`, reported on its own
    /// lane). Three indexed counts and no row reads: a cheap aggregate that
    /// is non-zero exactly when some drawer would be left unindexed with
    /// nothing queued to index it; `reindexMissing` is what queues them.
    /// Clamped at zero (the drawer count excludes restricted and secret
    /// drawers the Corpus may still index). Zero when no Corpus is registered.
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close) answers 0 without throwing; it mounts no queue. The registry
    /// is checked first because close drops the Corpus after the registry
    /// entry. A close, or a close and reopen, that lands during the counts
    /// caches nothing and answers 0, as for a stale handle. In this kit only
    /// the drain status reads it, and `drainStatuses` refuses a stale handle
    /// first.
    public func encodeUnqueuedOwed(_ handle: EstateHandle) async throws -> Int {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        guard registry[handle] != nil, let corpus = corpusKits[handle] else { return 0 }
        owedCountCalls += 1
        let eligible = try await estate(for: handle).countStatusDrawers().subjectEligible
        let indexed = try await corpus.count()
        let depth = try await corpus.ingestQueueDepth()
        let blocked = try await corpus.ingestBlockedOwed()
        let owed = max(0, eligible - indexed - depth.pending - depth.inFlight - blocked)
        // The counts were awaits: a close during them dropped this estate's
        // cache, and caching now would leave an entry behind for an estate
        // that is gone, or hand the earlier open's count to the next one.
        guard isStillOpen(handle, since: openGeneration) else { return 0 }
        // Every full computation on a still-open estate refreshes the status
        // cache, so a caller that asked for the exact count never leaves a
        // staler figure behind.
        encodeOwedCache[handle] = (owed, owedClock(), indexed, blocked)
        return owed
    }

    /// The longest a computed unqueued-owed count is reused (a change in the
    /// indexed or blocked count ends it sooner). A status poll arrives
    /// twice a second and the count reads every drawer page (its predicates
    /// test bitmaps and `content != ''`, which no index answers), so a poll must
    /// stay cheap; the settle gate only needs eventual truth.
    static let encodeOwedCacheTTL: TimeInterval = 30

    /// The unqueued-owed count as the status poll reports it, given the poll's
    /// own queue depth and its `indexed` (`corpus.count()`) and `blocked`
    /// (`ingestBlockedOwed`) reads. While the encode queue holds work
    /// (`pending + inFlight > 0`) the lane is already draining, so the extra
    /// owed count is reported as 0 without touching the drawer table, and the
    /// cache entry is dropped so the first poll after the queue empties
    /// recomputes. With an empty queue the cached count is reused while it is
    /// younger than `encodeOwedCacheTTL` and its indexed and blocked counts
    /// equal the poll's; otherwise it is computed again. With the queue empty,
    /// a drain that finished moved the drawers it owed to indexed or blocked, so
    /// a change in either makes the cached count stale; a drawer leaving the
    /// eligible set changes neither, and the TTL bounds that.
    func encodeUnqueuedOwedForStatus(
        _ handle: EstateHandle, pending: Int, inFlight: Int, indexed: Int, blocked: Int
    ) async throws -> Int {
        if pending + inFlight > 0 {
            encodeOwedCache[handle] = nil
            return 0
        }
        if let entry = encodeOwedCache[handle],
           owedClock().timeIntervalSince(entry.computedAt) < Self.encodeOwedCacheTTL,
           entry.indexed == indexed, entry.blocked == blocked {
            return entry.value
        }
        return try await encodeUnqueuedOwed(handle)
    }

    /// Replaces the clock the owed-count cache ages against (tests only).
    func setOwedClock(_ clock: @escaping @Sendable () -> Date) { owedClock = clock }

    /// Number of drawer-status counts run for the owed count (tests only).
    func owedCountCallCount() -> Int { owedCountCalls }
}

// CorpusContentEngine+QueueDrainBarrier.swift
//
// The encode drain barrier and the engine queue write bracket
// (overview: CorpusContentEngine+QueueDrainPass.swift).

import Foundation
import QueueKit

public extension CorpusContentEngine {

    // MARK: - Barrier / depth

    /// Block until the encode stream fully drains and its terminal queue writes commit,
    /// then publish the resident vector index (the bulk caller's searchability contract).
    ///
    /// - Parameter timeout: The wait window without observed progress. Two things re-arm
    ///   it: a committed outstanding count below every earlier committed reading of the
    ///   current attempt, and, once it has expired, work/phase counter movement since
    ///   the attempt's mark (initially the call's starting value) and beyond the most
    ///   recent busy-failure watermark. A successful counter check starts a new attempt:
    ///   it advances the mark and takes a fresh committed baseline. A depth low does
    ///   neither. A terminal reply alone never re-arms it.
    /// - Throws: `CorpusKitError.drainTimeout` if the stream makes no observable
    ///   progress in the window. Other queue and publication errors are unchanged.
    nonisolated func awaitIngestDrain(timeout: Duration = .seconds(30)) async throws {
        guard let mounted = await mountedIngestQueue() else { return }
        do {
            try await awaitCommittedIngestDrain(
                queue: mounted.queue, committed: mounted.committed, timeout: timeout)
        } catch {
            throw CorpusKitError.drainAwait(error)
        }
        try await publishVectorIndex()
    }

    /// The mounted queue and its committed reader, read in one actor turn so a
    /// concurrent remount cannot pair one mount's queue with another's reader.
    private func mountedIngestQueue() -> (queue: QueueKit, committed: PersistenceKitBackend?)? {
        guard let queue = ingestQueue else { return nil }
        return (queue, ingestCommittedQueue)
    }

    /// Wait until the stream is empty on the queue's own connection and in committed
    /// state. Runs off the actor, so the wait holds no accounting lock or actor turn
    /// across queue calls. The tick counter is checked off-actor after an expired
    /// window's depth poll, without first waiting for the engine actor.
    private nonisolated func awaitCommittedIngestDrain(
        queue: QueueKit, committed: PersistenceKitBackend?, timeout: Duration
    ) async throws {
        var mark = ingestDrainProgress.withLock { $0.completed }
        var deadline = ContinuousClock.now.advanced(by: timeout)
        // The committed low-water baseline lives for one attempt, as in the Rust port.
        // The committed reader runs no queue work, so it takes each attempt's baseline
        // before that attempt's first poll: a committed decrease below that baseline
        // inside the poll is then a new low. Without a reader the baseline is nil,
        // and the attempt's first certified poll sets it.
        var lowest = try await committed?.outstandingCount(stream: Self.encodeStreamID)
        while true {
            let depth = try await pollIngestDepth(queue: queue, committed: committed)
            if depth.own == 0 && depth.committed == 0 { return }
            var progressed = false
            if let low = depth.committed {
                // The first committed reading is a baseline, never progress.
                if let lowest, low < lowest { progressed = true }
                lowest = min(lowest ?? low, low)
            }
            if !progressed && ContinuousClock.now >= deadline {
                guard hasIngestDrainProgress(since: mark) else {
                    // The queue connection's own depths, as the Rust port reports them.
                    throw QueueError.drainTimeout(
                        pending: try await queue.pendingCount(stream: Self.encodeStreamID),
                        inFlight: try await queue.inFlightCount(stream: Self.encodeStreamID))
                }
                // Work progress starts a new attempt with a fresh mark and baseline.
                mark = ingestDrainProgress.withLock { $0.completed }
                lowest = try await committed?.outstandingCount(stream: Self.encodeStreamID)
                progressed = true
            }
            if progressed { deadline = ContinuousClock.now.advanced(by: timeout) }
            // QueueKit's latch cadence.
            try await Task.sleep(for: .milliseconds(20))
        }
    }

    /// One poll of the stream's outstanding count. `own` is read on the queue's own
    /// connection, which also sees its open transactions; a scripted queue may run
    /// work inside this read. `committed` is a count of committed rows only: the
    /// committed reader's, or without one, `own` when no engine queue write was
    /// open across the read. Otherwise it is nil, and that poll can neither empty
    /// the wait nor set a low.
    internal nonisolated func pollIngestDepth(
        queue: QueueKit, committed: PersistenceKitBackend?
    ) async throws -> (own: Int, committed: Int?) {
        if let committed {
            let own = try await queue.outstandingCount(stream: Self.encodeStreamID)
            return (own, try await committed.outstandingCount(stream: Self.encodeStreamID))
        }
        let generation = ingestDrainCompletion.withLock { $0.generation }
        let own = try await queue.outstandingCount(stream: Self.encodeStreamID)
        let settled = ingestDrainCompletion.withLock { $0.active == 0 && $0.generation == generation }
        return (own, settled ? own : nil)
    }

    /// Run one engine queue write (an enqueue, a claim or a terminal reply) as open
    /// until it returns, after its commit or rollback. A poll without a committed
    /// reader does not trust a count read across it.
    internal func withIngestQueueWrite<T: Sendable>(
        _ write: @Sendable () async throws -> T
    ) async rethrows -> T {
        ingestDrainCompletion.withLock { $0.active += 1 }
        defer {
            ingestDrainCompletion.withLock {
                $0.active -= 1
                $0.generation &+= 1
            }
        }
        return try await write()
    }
}

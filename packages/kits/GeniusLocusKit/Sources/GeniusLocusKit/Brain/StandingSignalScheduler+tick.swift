import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Advance the scheduler at `now`. Every signal whose trigger is
    /// due has its `emit` closure invoked; emissions are enqueued on
    /// the serial QueueKit lane; the queue is then drained
    /// synchronously in submission order.
    ///
    /// Determinism: each emission draws the next HLC as it is enqueued, so
    /// emissions drain in the order signals were evaluated (sorted by
    /// `SignalID.rawValue`). The drain processes them FIFO via QueueKit's
    /// `.serializable` claim.
    ///
    /// Throws `GeniusLocusKitError.counterExhausted` when the HLC generator
    /// refuses a stamp while a signal's emissions are enqueued. The refused
    /// emission is not enqueued, the emissions already enqueued stay, that
    /// signal's `lastRunAt` is not advanced, its state returns to what it was
    /// before the fire, and no further signal fires this tick; the lane is
    /// drained first (a drained emission sets `.lastRan` as usual), then the
    /// refusal is thrown. An error from that drain is thrown in its place.
    public func tick(now: Date) async throws {
        // Phase 1: evaluate due signals and enqueue their emissions.
        for id in signals.keys.sorted(by: { $0.rawValue < $1.rawValue }) {
            guard let spec = signals[id] else { continue }
            let due = await isDue(spec: spec, signalID: id, now: now)
            guard due else { continue }
            let priorState = states[id]
            states[id] = .queued
            let context = SignalContext(
                signalID: id, handle: handle, now: now,
                lastRunAt: lastRunAt[id])
            let emissions = await spec.emit(context)
            try await enqueueAll(emissions, for: id, restoring: priorState, now: now)
            lastRunAt[id] = now
            if emissions.isEmpty {
                states[id] = .lastRan
            }
            // Else state becomes .running while drain executes; the
            // drain loop transitions to .lastRan after applying.
        }
        // Phase 2: drain the serial lane. Single-drainer policy: one
        // job at a time, FIFO. QueueKit's `.serializable` guard
        // ensures we never double-claim.
        try await drainAll(now: now)
    }

    private func isDue(spec: SignalSpec, signalID: SignalID, now: Date) async -> Bool {
        switch spec.trigger {
        case .interval(let seconds):
            guard let last = lastRunAt[signalID] else { return true }
            return now.timeIntervalSince(last) >= seconds
        case .event:
            // Event triggers do not fire from tick; they require
            // explicit `requestFire`. Tick treats them as never-due.
            return false
        case .condition(let predicate):
            // Condition predicates are async; the scheduler awaits the
            // closure inline. The actor's isolation serialises every
            // tick, so the predicate observes a consistent context
            // snapshot.
            let signalContext = SignalContext(
                signalID: signalID, handle: handle, now: now,
                lastRunAt: lastRunAt[signalID])
            return await predicate.evaluate(signalContext)
        }
    }
}

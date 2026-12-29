import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Fire an event-trigger signal explicitly. Architecture spec §11.3
    /// allows event-driven and condition-driven triggers; this is the
    /// scheduler-side entry point the application uses to notify of
    /// an external event. The signal's `emit` closure runs, emissions
    /// are enqueued, and the lane is drained.
    ///
    /// Throws `GeniusLocusKitError.counterExhausted` when the HLC generator
    /// refuses a stamp: the refused emission is not enqueued, the ones already
    /// enqueued stay, `lastRunAt` is not advanced, the signal's state returns
    /// to what it was before the fire, and the lane is drained (a drained
    /// emission sets `.lastRan` as usual) before the refusal is thrown. An
    /// error from that drain is thrown in its place.
    public func requestFire(_ signalID: SignalID, now: Date) async throws {
        guard let spec = signals[signalID] else {
            throw GeniusLocusKitError.schedulerSignalNotRegistered(signalID)
        }
        let priorState = states[signalID]
        states[signalID] = .queued
        let context = SignalContext(
            signalID: signalID, handle: handle, now: now,
            lastRunAt: lastRunAt[signalID])
        let emissions = await spec.emit(context)
        try await enqueueAll(emissions, for: signalID, restoring: priorState, now: now)
        lastRunAt[signalID] = now
        if emissions.isEmpty {
            states[signalID] = .lastRan
        }
        try await drainAll(now: now)
    }
}

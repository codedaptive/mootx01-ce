// The `StandingSignalScheduler` step that enqueues one fire's emissions and handles a refused HLC stamp.
import Foundation

extension StandingSignalScheduler {

    /// Enqueues `emissions` in order. On a refused stamp the signal's state is
    /// put back to `priorState` (its state before this fire), the emissions
    /// already enqueued are drained (each drained one sets `.lastRan`), then
    /// `GeniusLocusKitError.counterExhausted` is thrown so the caller fires
    /// nothing more.
    internal func enqueueAll(
        _ emissions: [SignalEmission], for signalID: SignalID,
        restoring priorState: SignalState?, now: Date
    ) async throws {
        do {
            for emission in emissions {
                try await enqueue(emission, for: signalID, now: now)
            }
        } catch GeniusLocusKitError.counterExhausted {
            states[signalID] = priorState
            try await drainAll(now: now)
            throw GeniusLocusKitError.counterExhausted
        }
    }
}

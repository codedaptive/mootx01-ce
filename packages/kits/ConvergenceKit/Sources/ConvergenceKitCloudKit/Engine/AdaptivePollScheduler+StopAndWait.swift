// AdaptivePollScheduler+StopAndWait.swift
//
// The awaited stop of the poll loop. `CloudKitSyncEngine.disable()` uses it so
// no poll pull outlives disable (SPEC I-2).

extension AdaptivePollScheduler {

    /// Cancels the loop like `stop()`, then waits for the loop to end, including
    /// a pull already in flight.
    ///
    /// Once the loop task is cancelled, `finishIteration` returns without
    /// starting a new pull and `prepareSleep` returns nil, so the loop ends after
    /// the pull in flight (and its GC call) completes. A scheduler that was never
    /// started, or is already stopped, returns at once.
    func stopAndWait() async {
        let loopTask = _loopTask
        stop()
        await loopTask?.value
    }
}

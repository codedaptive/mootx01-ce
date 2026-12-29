// OutboxDrainDebouncer+Cancel.swift
//
// cancel(): the teardown that leaves the trigger silent (I-2).

import Foundation

extension OutboxDrainDebouncer {

    // MARK: - cancel()

    /// Cancel the debouncer and await the owned task.
    ///
    /// After cancel() returns, triggerFn will NOT be called — even if arm() was
    /// invoked just before cancel(). Three-layer guarantee:
    ///
    /// 1. generation is incremented: any queued fireTrigger(generation:) sees a
    ///    stale token and returns immediately.
    /// 2. task?.cancel() signals cancellation to the sleeping task; it throws
    ///    CancellationError and exits without calling fireTrigger.
    /// 3. await t?.value waits for the task to finish. If the task already
    ///    completed its sleep and is queued to call fireTrigger, this suspend
    ///    lets fireTrigger run (where the generation mismatch short-circuits it)
    ///    before returning. After await returns, the trigger is provably silent.
    public func cancel() async {
        // Invalidate any pending fireTrigger before suspending.
        generation &+= 1
        task?.cancel()
        let t = task
        task = nil
        firstArmTime = nil
        // Await after clearing task/firstArmTime. If fireTrigger() runs while
        // we are suspended here, it will see (generation != self.generation)
        // from the increment above and return immediately.
        await t?.value
    }
}

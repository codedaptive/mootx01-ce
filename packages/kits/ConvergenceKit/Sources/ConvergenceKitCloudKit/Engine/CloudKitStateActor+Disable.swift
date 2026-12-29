// CloudKitStateActor+Disable.swift
//
// `disable()`: ends the enabled session and tears down observers, subscribers,
// the drain debouncer and the session's state.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {
    /// End the enabled session before awaiting teardown. Pushes waiting on a retry-after
    /// floor reject this session when they resume, even if enable has since completed.
    func disable() async {
        isEnabled = false
        pushSessionGeneration &+= 1
        // Discard the pending floor so re-enable starts fresh, and invalidate floor snapshots.
        pendingPushFloorMs = nil
        pendingPushFloorGeneration &+= 1
        // Await each cancelled observer (I-2), before the debouncer is cancelled
        // and the manifest cleared: a capture in flight when disable() starts
        // finishes, with its fence check, once its outbound authorizer returns
        // (cancelling does not by itself resume a suspended authorizer, so
        // disable() waits for it), and the
        // debouncer arm() that closes it is cancelled with the debouncer below.
        let tasks = observerTasks
        observerTasks.removeAll()
        for task in tasks { task.cancel() }
        for task in tasks { _ = await task.value }
        for sub in subscribers { sub.finish() }
        subscribers.removeAll()
        // The outbound queue is the durable _ck_outbox side table; no in-memory
        // queue to clear. Outbox entries survive disable(), and the next enable()
        // schedules their delivery through its drain debouncer. This is the durability
        // guarantee: the outbox survives process death and disable/enable cycles.

        // Cancel the drain debouncer and AWAIT its task (I-2 deterministic teardown).
        // After cancel() returns, no push will fire — even if arm() was called
        // moments before disable(). The await closes the race window where the
        // debouncer's sleep just completed and the trigger is queued to run.
        await drainDebouncer?.cancel()
        drainDebouncer = nil

        manifest = nil
        storage = nil
        database = nil
        currentIdentity = nil
        identityStore = nil
        _secretSyncPolicyStore = nil
        _secretSyncFreshnessTransport = nil
    }
}

// CloudKitStateActor+TwoEstateFixture.swift
//
// Test-only seams on CloudKitStateActor that TwoEstateFixture uses to inject the
// shared CloudZoneFake, detach the background drain and order HLCs between estates.
//
// HLC ordering for LWW scenarios:
//   advanceClock(by:) on CloudKitStateActor moves the HLC generator's state
//   forward to now + millis without sleeping or minting, establishing
//   happens-before ordering between estates. When the generator is already at
//   or past that time it is a no-op. Used by scenario (b) to ensure estate A
//   writes with a strictly higher HLC.

import Foundation
import ConvergenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - CloudKitStateActor test extensions

/// Extensions that expose test-only seams on CloudKitStateActor.
/// These run on the actor's executor (actor isolation preserved) so
/// property mutations are safe without additional locking.
extension CloudKitStateActor {

    /// Inject a test database before enable(). Must be called before enable().
    func setTestDatabase(_ db: any CloudKitDatabaseProtocol) {
        _testDatabase = db
    }

    /// Replace the sleep that a push waits on before its next CloudKit call when a
    /// server retry-after floor is pending. A test passes a `ManualSleeper` so it,
    /// not the clock, decides when that wait ends.
    func setTestPushSleep(_ sleep: @escaping SchedulerSleepFn) {
        _pushSleep = sleep
    }

    /// Detaches the background outbox drain.
    ///
    /// Every `enable()` builds an `OutboxDrainDebouncer`, arms it when outbox
    /// leftovers exist, and every observed write re-arms it. Its trigger pushes
    /// once writes have been quiet for the coalescing window. A fixture that
    /// drives transport explicitly must not have that push land in the middle of
    /// a scenario, so a restarted engine is handed back without it. The reference
    /// is cleared before `cancel()` is awaited: `cancel()` suspends, and an
    /// observer's `recordOutbound` running in that gap would otherwise arm the
    /// debouncer that is being cancelled.
    func detachDrainDebouncer() async {
        let debouncer = drainDebouncer
        drainDebouncer = nil
        await debouncer?.cancel()
    }

    /// Move the HLC generator to `nowMillis() + millis` without sleeping or
    /// minting a stamp. Used to establish HLC ordering between writes on
    /// different estates (e.g. scenario (b): estate A writes with a higher HLC
    /// than estate B).
    ///
    /// When the target is past the generator's physical time, the state is set
    /// to `(target, 0)`, the state `send(now: target)` would leave. Otherwise
    /// the state is left as it is: it is already at or past the target, and the
    /// next `send` still advances past it.
    func advanceClock(by millis: Int64) {
        let target = nowMillis() + millis
        if target > hlcGenerator.currentTime().physicalTime {
            hlcGenerator = HLCGenerator(nodeID: hlcGenerator.nodeID, lastPhysical: target, lastLogical: 0)
        }
    }
}

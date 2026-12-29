// CacheInvalidatorConsumptionWaitTests.swift
//
// The package test seam `CacheInvalidator.waitForConsumedChanges(_:timeout:)`
// (K-480 follow-up). PostgreSQL cache tests await it before warming a row, so a
// wait that never ends would hang the test that is meant to catch a missing
// change. These tests pin the bound: a wait ends with false on timeout and on
// task cancellation, with true once the change is consumed, and with false
// once observation ends.
//
// No server is needed. The invalidator consumes a hand-made AsyncStream through
// the `package init(cache:changes:)`, so the test controls exactly which
// changes are emitted. Each elapsed upper bound is checked after the wait
// returns: a wait that ended by its deliberately long 60-second timeout fails it.
// The 30-second bound leaves a wide margin for scheduling delay on a loaded machine.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory

@Suite("CacheInvalidatorConsumptionWaitTests")
struct CacheInvalidatorConsumptionWaitTests {

    /// Upper bound, checked after a wait returns, below `long`: an elapsed time under
    /// it shows the wait ended without waiting out its 60 s timeout.
    private static let returnedBeforeLongTimeout: Duration = .seconds(30)

    /// A timeout long enough that a wait ending inside `returnedBeforeLongTimeout`
    /// cannot have ended by timing out.
    private static let long: Duration = .seconds(60)

    /// A CachingRowStore over an empty InMemory store. Evicting an absent entry
    /// is a no-op, so the invalidator's consumption is the only thing measured.
    private static func makeCache() -> CachingRowStore {
        let backing = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        return CachingRowStore(
            backing: backing.rowStore,
            config: EstateCacheConfig(enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2)
        )
    }

    @Test("a wait for a change that is never emitted returns false at its timeout")
    func waitForNeverEmittedChangeTimesOut() async {
        // The continuation is held so the stream stays open: nothing is yielded
        // and nothing finishes it.
        let (changes, continuation) = AsyncStream<TableChange>.makeStream()
        let invalidator = CacheInvalidator(cache: Self.makeCache(), changes: changes)

        let clock = ContinuousClock()
        let start = clock.now
        let consumed = await invalidator.waitForConsumedChanges(1, timeout: .milliseconds(100))
        let elapsed = clock.now - start

        #expect(consumed == false)
        #expect(elapsed >= .milliseconds(100))
        #expect(elapsed < Self.returnedBeforeLongTimeout, "the expired wait must return before the 30 s hang guard")
        invalidator.cancel()
        continuation.finish()
    }

    @Test("a wait whose task is cancelled returns false without waiting out its timeout")
    func cancelledWaitReturnsFalse() async throws {
        let (changes, continuation) = AsyncStream<TableChange>.makeStream()
        let invalidator = CacheInvalidator(cache: Self.makeCache(), changes: changes)
        defer {
            invalidator.cancel()
            continuation.finish()
        }
        let clock = ContinuousClock()

        // Cancelled before the wait starts: the waiter is never parked.
        let early = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            return await invalidator.waitForConsumedChanges(1, timeout: Self.long)
        }
        let earlyStart = clock.now
        #expect(await early.value == false)
        #expect(clock.now - earlyStart < Self.returnedBeforeLongTimeout, "the wait must return without waiting out its 60 s timeout")

        // Cancel a waiter known to be parked, so this exercises registered-waiter cancellation.
        let parked = Task {
            await invalidator.waitForConsumedChanges(1, timeout: Self.long)
        }
        defer { parked.cancel() }
        let registrationDeadline = clock.now.advanced(by: .seconds(10))
        while await invalidator.parkedWaiterCount() != 1 {
            try #require(clock.now < registrationDeadline, "the waiter must park within the 10 s registration watchdog")
            await Task.yield()
        }
        let parkedStart = clock.now
        parked.cancel()
        #expect(await parked.value == false)
        #expect(clock.now - parkedStart < Self.returnedBeforeLongTimeout, "the wait must return without waiting out its 60 s timeout")
    }

    @Test("a wait satisfied by one consumed change returns true; one outliving observation returns false")
    func consumedChangeSatisfiesWait() async {
        let (changes, continuation) = AsyncStream<TableChange>.makeStream()
        let invalidator = CacheInvalidator(cache: Self.makeCache(), changes: changes)

        // A waiter that times out first leaves nothing behind that blocks a later count.
        #expect(await invalidator.waitForConsumedChanges(1, timeout: .milliseconds(10)) == false)

        continuation.yield(TableChange(table: "things", event: .delete, rowKey: UUID()))
        #expect(await invalidator.waitForConsumedChanges(1, timeout: Self.long))

        // Ending the stream ends observation: a wait for a second change ends
        // with false rather than waiting out its timeout.
        let clock = ContinuousClock()
        let start = clock.now
        continuation.finish()
        #expect(await invalidator.waitForConsumedChanges(2, timeout: Self.long) == false)
        #expect(clock.now - start < Self.returnedBeforeLongTimeout, "the wait must return without waiting out its 60 s timeout")
        invalidator.cancel()
    }
}

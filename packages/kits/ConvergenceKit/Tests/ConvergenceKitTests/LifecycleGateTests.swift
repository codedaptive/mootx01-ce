// LifecycleGateTests.swift
//
// Pure unit tests for LifecycleGate: a free gate grants at once, a held gate
// queues callers and grants them in arrival order, and the last release frees it;
// withTurn releases the turn on success and on throw. "Free" is asked with the
// gateIsFree probe, so a leaked turn fails the assertion instead of hanging.

import Testing
@testable import ConvergenceKit

@Suite("LifecycleGate")
struct LifecycleGateTests {
    @Test("free gate grants at once; held gate grants FIFO; last release frees it")
    func acquireReleaseOrder() async {
        let gate = LifecycleGate()
        let log = TurnLog()

        // (a) Free: acquire returns at once and holds the gate, so a probe queues behind it.
        await gate.acquire()
        let held = await gateIsFree(gate)
        #expect(held.free == false)
        await gate.release()
        await held.probe.value

        // (b) Held: arrival order is forced by starting each acquirer only after the previous one is queued.
        await gate.acquire()
        let second = Task {
            await gate.acquire()
            await log.append("second")
            await gate.release()
        }
        #expect(await waitUntilQueued(gate, count: 1))
        let third = Task {
            await gate.acquire()
            await log.append("third")
            await gate.release()
        }
        #expect(await waitUntilQueued(gate, count: 2))
        #expect(await gate.waitingCount == 2)
        #expect(await log.entries == [])

        await gate.release()
        await second.value
        await third.value
        #expect(await log.entries == ["second", "third"])

        // (c) Free again after the last release.
        #expect(await gateIsFree(gate).free)
    }

    @Test("withTurn returns the body's value, rethrows its error, and frees the gate either way")
    func withTurnReleases() async {
        let gate = LifecycleGate()

        // (a) Success: the body's value comes back; the gate is free afterwards.
        #expect(await gate.withTurn { 42 } == 42)
        #expect(await gateIsFree(gate).free)

        // (b) Throw: the body's error propagates; the gate is free afterwards.
        await #expect(throws: TurnError.boom) {
            try await gate.withTurn { () throws -> Int in throw TurnError.boom }
        }
        #expect(await gateIsFree(gate).free)
    }
}

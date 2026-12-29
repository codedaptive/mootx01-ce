// LifecycleGateSupport.swift
//
// Setup for LifecycleGateTests: a turn log, a bounded wait until callers are queued at
// the gate, a probe that says whether the gate is free, and the error a withTurn
// body throws.

@testable import ConvergenceKit

actor TurnLog {
    private(set) var entries: [String] = []
    func append(_ entry: String) { entries.append(entry) }
}

/// Whether `count` callers are queued at `gate` within `limit` yields; a yield count, not a clock.
func waitUntilQueued(_ gate: LifecycleGate, count: Int, limit: Int = 100_000) async -> Bool {
    for _ in 0..<limit {
        if await gate.waitingCount >= count { return true }
        await Task.yield()
    }
    return await gate.waitingCount >= count
}

private actor ProbeFlag {
    private(set) var done = false
    func finish() { done = true }
}

/// Says whether `gate` is free without hanging on a held one. A probe task acquires, releases, then finishes.
/// `free` is true once the probe has finished: it took the turn and gave it back, so the gate is free again.
/// `free` is false once the probe is queued behind a holder, so call it with no other acquirer pending. A caller
/// holding the gate then releases and awaits `probe`, which takes the turn and ends it. A turn leaked by the code
/// under test leaves the probe queued for good: the assertion on `free` fails and the test returns, since
/// nothing awaits the probe.
func gateIsFree(_ gate: LifecycleGate) async -> (free: Bool, probe: Task<Void, Never>) {
    let flag = ProbeFlag()
    let probe = Task {
        await gate.acquire()
        await gate.release()
        await flag.finish()
    }
    while true {
        if await flag.done { return (true, probe) }
        if await gate.waitingCount > 0 { return (false, probe) }
        await Task.yield()
    }
}

enum TurnError: Error { case boom }

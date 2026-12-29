// GovernorStopTests.swift
//
// Tests for the AutonomicGovernor stop path, at its stop registry.
//
// A host stops an estate's governor with `requestStop()` (one-way, non-blocking)
// or `stop()`. These tests pin the registry's part of the contract:
//   6. no new duty starts once a stop is requested, at the registry.
//   7. the registry sleep ends early when stop arrives from another Task.
//
// The registry-only tests reach no emitter and hold no lock.

import Foundation
import Testing
@testable import NeuronKit

/// Counts what the injected graph-analytics duty did. Actor-isolated so the
/// duty Task and the test can share it without a data race.
actor GovernorStopDutyProbe {
    private(set) var started = 0
    private(set) var completed = 0
    private(set) var sawCancellation = 0

    func begin() { started += 1 }
    func finish(cancelled: Bool) {
        completed += 1
        if cancelled { sawCancellation += 1 }
    }
}

@Suite("AutonomicGovernor stop and join", .serialized)
struct GovernorStopTests {

    // MARK: 6. no new duty after a stop request

    @Test("spawnDuty refuses the body once a stop is requested")
    func registryRefusesDutyAfterStop() async throws {
        let registry = GovernorStopRegistry()
        let probe = GovernorStopDutyProbe()

        registry.requestStop()
        let spawned = registry.spawnDuty { await probe.begin() }

        #expect(spawned == false, "spawnDuty must refuse after requestStop()")
        #expect(registry.inFlightCount == 0)
        // Give a wrongly started Task time to run its first line.
        try await Task.sleep(nanoseconds: 100_000_000)
        #expect(await probe.started == 0, "a refused duty body must never run")
    }

    // MARK: 7. registry sleep ends early on stop

    @Test("stop wakes a registry sleep that is already waiting")
    func stopWakesASleepingWaiter() async throws {
        let registry = GovernorStopRegistry()
        let clock = ContinuousClock()
        let t0 = clock.now

        let sleeper = Task { await registry.sleepBetweenTicks(nanoseconds: 30_000_000_000) }
        try await Task.sleep(nanoseconds: 50_000_000)
        registry.requestStop()
        await sleeper.value
        let elapsed = clock.now - t0

        #expect(elapsed < .seconds(2),
            "sleepBetweenTicks must end on stop, not after its 30 s duration; took \(elapsed)")
    }
}

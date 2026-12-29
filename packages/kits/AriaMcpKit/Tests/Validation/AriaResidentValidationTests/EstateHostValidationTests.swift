// EstateHostValidationTests.swift
//
// Validation test of the per-estate host (EstateHost). A measured time
// compared with a bound is a validation test.
//
// Name: T2, stop latency while a duty worker sleeps on a one-hour cadence: the
// wall-clock time `EstateHost.stop()` takes to return once the worker has
// reached its sleep. Threshold: 5 s. Source: the test's own bound (T2's
// title), kept as the validation bound.
// Stop wakes every sleeper, so it never waits out the one-hour cadence.
//
// The rest of the EstateHost tests are in the unit target
// (Tests/AriaResidentTests/EstateHostTests.swift and its + files) and the
// integration target (Tests/Integration/AriaResidentIntegrationTests/EstateHostTests.swift
// and its + files).

import Testing
import GeniusLocusKit
import AriaResidentTestSupport
@testable import AriaResident

@Suite("EstateHost lifecycle and mount composition", .serialized)
struct EstateHostTests {

    // MARK: - T2 interruptible sleep

    @Test("T2 stop returns within 5 s while workers sleep on long cadences",
          .timeLimit(.minutes(1)))
    func t2StopInterruptsDutySleep() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.host, dutyCadenceSeconds: 3600))
        try await host.start()
        // Give the worker time to reach its sleep. The sleep is what must wake.
        try await Task.sleep(for: .milliseconds(200))
        let live = await host.liveWorkerCount
        #expect(live > 0)

        let began = ContinuousClock.now
        let report = await host.stop()
        let elapsed = ContinuousClock.now - began

        #expect(elapsed < .seconds(5))
        #expect(report.liveWorkersAtClose == 0)
    }
}

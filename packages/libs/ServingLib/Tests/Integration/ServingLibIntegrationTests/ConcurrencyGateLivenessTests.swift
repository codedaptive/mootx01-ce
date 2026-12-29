import Testing
import ServingLibTestSupport
import ServingLib

@Suite struct ConcurrencyGateLivenessTests {
    @Test func gateShedPastBoundReportsThroughInstalledMonitor() async throws {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        #expect(gate.installLivenessMonitor(monitor))
        try #require(await gate.tryAcquire())
        defer { gate.release() }

        #expect(gate.tryEnqueue() == false)
        clock.advance(by: .seconds(900))
        #expect(gate.tryEnqueue() == false)
        #expect(reports.snapshot().count == 1)
        #expect(reports.snapshot() == [GateLivenessFailure(
            bound: .seconds(900), stalledFor: .seconds(900), maxConcurrent: 1, maxQueued: 0
        )])
    }

    @Test func gateReleaseClosesStall() async throws {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        #expect(gate.installLivenessMonitor(monitor))
        try #require(await gate.tryAcquire())

        #expect(gate.tryEnqueue() == false)
        gate.release()
        clock.advance(by: .seconds(900))
        monitor.gateShed(maxConcurrent: 1, maxQueued: 0)
        #expect(reports.snapshot().count == 0)
        try #require(await gate.tryAcquire())
        defer { gate.release() }
        #expect(gate.tryEnqueue() == false)
        clock.advance(by: .seconds(800))
        #expect(gate.tryEnqueue() == false)
        #expect(reports.snapshot().count == 0)
    }

    @Test func secondInstallIsRefused() async throws {
        let clock = GateLivenessTestClock()
        let firstReports = GateLivenessReports()
        let secondReports = GateLivenessReports()
        let first = GateLivenessMonitor(clock: clock, report: { firstReports.append($0) })
        let second = GateLivenessMonitor(clock: clock, report: { secondReports.append($0) })
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        #expect(gate.installLivenessMonitor(first) == true)
        #expect(gate.installLivenessMonitor(second) == false)
        try #require(await gate.tryAcquire())
        defer { gate.release() }

        #expect(gate.tryEnqueue() == false)
        clock.advance(by: .seconds(900))
        #expect(gate.tryEnqueue() == false)
        #expect(firstReports.snapshot().count == 1)
        #expect(firstReports.snapshot() == [GateLivenessFailure(
            bound: .seconds(900), stalledFor: .seconds(900), maxConcurrent: 1, maxQueued: 0
        )])
        #expect(secondReports.snapshot().count == 0)
    }
}

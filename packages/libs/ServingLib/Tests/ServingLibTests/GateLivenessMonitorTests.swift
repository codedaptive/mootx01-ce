import Testing
import ServingLib
import ServingLibTestSupport

@Suite struct GateLivenessMonitorTests {
    @Test func fullGateWithNoCompletionReportsOncePastBound() {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })

        #expect(monitor.bound == .seconds(900))
        #expect(GateLivenessMonitor.defaultBound == .seconds(900))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(900))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        #expect(reports.snapshot() == [GateLivenessFailure(
            bound: .seconds(900), stalledFor: .seconds(900), maxConcurrent: 4, maxQueued: 2
        )])
        clock.advance(by: .seconds(1))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(4099))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        #expect(reports.snapshot().count == 1)
    }

    @Test func fullGateJustUnderBoundDoesNotReport() {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })

        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(900) - .milliseconds(1))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        #expect(reports.snapshot().count == 0)
    }

    @Test func fullGateThatKeepsCompletingNeverReports() {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })

        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(600))
        monitor.requestCompleted()
        clock.advance(by: .seconds(100))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(600))
        monitor.requestCompleted()
        clock.advance(by: .seconds(100))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(200))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        #expect(reports.snapshot().count == 0)
    }

    @Test func gateThatIsNotFullNeverReports() {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })

        monitor.gateAdmitted()
        clock.advance(by: .seconds(5000))
        monitor.requestCompleted()
        clock.advance(by: .seconds(5000))
        monitor.gateAdmitted()
        monitor.requestCompleted()
        #expect(reports.snapshot().count == 0)
    }

    @Test func newStallAfterRecoveryReportsAgain() {
        let clock = GateLivenessTestClock()
        let reports = GateLivenessReports()
        let monitor = GateLivenessMonitor(clock: clock, report: { reports.append($0) })

        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        clock.advance(by: .seconds(900))
        monitor.gateShed(maxConcurrent: 4, maxQueued: 2)
        #expect(reports.snapshot().count == 1)
        monitor.requestCompleted()
        monitor.gateShed(maxConcurrent: 3, maxQueued: 1)
        clock.advance(by: .seconds(901))
        monitor.gateShed(maxConcurrent: 3, maxQueued: 1)
        #expect(reports.snapshot() == [
            GateLivenessFailure(bound: .seconds(900), stalledFor: .seconds(900), maxConcurrent: 4, maxQueued: 2),
            GateLivenessFailure(bound: .seconds(900), stalledFor: .seconds(901), maxConcurrent: 3, maxQueued: 1),
        ])
    }
}

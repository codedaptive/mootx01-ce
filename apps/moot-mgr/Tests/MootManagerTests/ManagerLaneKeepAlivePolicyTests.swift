import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAlivePolicyTests {
    @Test func unverifiedStops() {
        #expect(ManagerLaneKeepAlivePolicy.next(after: .failed(.daemonNotVerified)) == .stop)
    }

    @Test(arguments: [
        (ManagerLaneOutcome.failed(.throttled(retryAfterSeconds: 30)), 30),
        (.failed(.throttled(retryAfterSeconds: 2)), 5),
        (.failed(.throttled(retryAfterSeconds: nil)), 5),
        (.failed(.busy(retryAfterSeconds: 12)), 12),
        (.failed(.busy(retryAfterSeconds: 1)), 5),
        (.failed(.busy(retryAfterSeconds: nil)), 5)
    ])
    func retryFloor(example: (ManagerLaneOutcome, Int)) {
        #expect(ManagerLaneKeepAlivePolicy.next(after: example.0) == .wait(seconds: example.1))
    }

    @Test(arguments: [ManagerLaneOutcome.failed(.laneNotRunning), .failed(.unreachable),
                      .needsPassword, .connected, .failed(.passwordWrong), .failed(.weakVerifier)])
    func ordinaryOutcomesWaitFive(outcome: ManagerLaneOutcome) {
        #expect(ManagerLaneKeepAlivePolicy.next(after: outcome) == .wait(seconds: 5))
    }

    @Test func intervalIsFive() {
        #expect(ManagerLaneKeepAlivePolicy.intervalSeconds == 5)
    }
}

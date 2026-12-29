import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAliveStepPolicyTests {
    @Test(arguments: [ManagerLaneError.throttled(retryAfterSeconds: 1), .badResponse, .unreachable])
    func unverifiedFinishFailureStops(error: ManagerLaneError) {
        let check = ManagerLaneCheck(.failed(error), failedStep: .finish, serverVerified: false)
        #expect(ManagerLaneKeepAlivePolicy.next(after: check) == .stop)
    }

    @Test(arguments: [
        (ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 30)), failedStep: .start), 30),
        (ManagerLaneCheck(.failed(.busy(retryAfterSeconds: nil)), failedStep: .start), 5),
        (ManagerLaneCheck(.failed(.unavailable), failedStep: .ping, serverVerified: true), 5),
        (ManagerLaneCheck(.failed(.laneNotRunning)), 5)
    ])
    func otherFailuresContinue(example: (ManagerLaneCheck, Int)) {
        #expect(ManagerLaneKeepAlivePolicy.next(after: example.0) == .wait(seconds: example.1))
    }
}

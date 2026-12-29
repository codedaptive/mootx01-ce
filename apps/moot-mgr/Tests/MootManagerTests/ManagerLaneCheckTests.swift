import Testing
@testable import MootManager

@Suite struct ManagerLaneCheckTests {
    @Test(arguments: [
        (ManagerLaneOutcome.failed(.throttled(retryAfterSeconds: 1)), ManagerLaneStep?.some(.finish),
         ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false)),
        (.failed(.badResponse), .some(.ping),
         ManagerLaneCheck(.failed(.badResponse), failedStep: .ping, serverVerified: true)),
        (.connected, .some(.ping),
         ManagerLaneCheck(.connected, failedStep: nil, serverVerified: true)),
        (.needsPassword, nil,
         ManagerLaneCheck(.needsPassword, failedStep: nil, serverVerified: false)),
        (.failed(.laneNotRunning), nil,
         ManagerLaneCheck(.failed(.laneNotRunning), failedStep: nil, serverVerified: false)),
    ])
    func checkFromLastStep(outcome: ManagerLaneOutcome, lastStep: ManagerLaneStep?, expected: ManagerLaneCheck) {
        #expect(ManagerLaneCheck(outcome, lastStep: lastStep) == expected)
    }
}

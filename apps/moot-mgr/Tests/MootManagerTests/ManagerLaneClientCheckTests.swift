import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientCheckTests {
    @Test(arguments: [
        (ManagerLaneClientTokenTransport.Mode.finishThrottle, ManagerLaneOutcome.failed(.throttled(retryAfterSeconds: 1)), ManagerLaneStep.finish),
        (.malformedFinish, .failed(.badResponse), .finish),
        (.startThrottle, .failed(.throttled(retryAfterSeconds: 30)), .start),
        (.startBusy, .failed(.busy(retryAfterSeconds: nil)), .start)
    ])
    func failedExchangeReportsStep(example: (ManagerLaneClientTokenTransport.Mode, ManagerLaneOutcome, ManagerLaneStep)) async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.setMode(example.0)
        #expect(await client.statusCheck() == ManagerLaneCheck(example.1, failedStep: example.2, serverVerified: false))
    }

    @Test func heldTokenPingFailureIsVerified() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.pingUnavailable)
        #expect(await client.statusCheck() == ManagerLaneCheck(.failed(.unavailable), failedStep: .ping, serverVerified: true))
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let recovery = Array(await lane.recorded().dropFirst(4))
        #expect(recovery.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(recovery.last?.headers["Authorization"] == "Bearer token-2")
    }

    @Test func noCredentialHasNoFailedStep() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.statusCheck() == ManagerLaneCheck(.needsPassword, failedStep: nil, serverVerified: false))
        #expect(await lane.recorded().isEmpty)
    }

    @Test func connectedPingIsVerified() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        #expect(await client.statusCheck() == ManagerLaneCheck(.connected, failedStep: nil, serverVerified: true))
    }
}

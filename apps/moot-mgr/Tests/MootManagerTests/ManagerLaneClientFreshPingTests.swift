import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientFreshPingTests {
    @Test(arguments: [
        (ManagerLaneClientTokenTransport.Mode.pingNonJSON, ManagerLaneOutcome.failed(.badResponse)),
        (.pingMissingResult, .failed(.badResponse)),
        (.pingServerError, .failed(.refused(status: 500, code: "failure"))),
        (.pingThrottle, .failed(.throttled(retryAfterSeconds: 30))),
        (.pingDisconnected, .failed(.unreachable))
    ])
    func failedFreshPingDropsTokenBeforeNextStatus(example: (ManagerLaneClientTokenTransport.Mode, ManagerLaneOutcome)) async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        let beforeFault = await lane.recorded().count
        await lane.expire()
        await lane.setMode(example.0)
        #expect(await client.status() == example.1)
        let faultRequests = Array(await lane.recorded().dropFirst(beforeFault))
        #expect(faultRequests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(faultRequests.last?.headers["Authorization"] == "Bearer token-2")

        let beforeRecovery = await lane.recorded().count
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let recovery = Array(await lane.recorded().dropFirst(beforeRecovery))
        #expect(recovery.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(recovery.allSatisfy { $0.headers["Authorization"] != "Bearer token-2" })
    }
}

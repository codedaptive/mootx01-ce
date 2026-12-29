import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenPingTests {
    @Test(arguments: [
        (ManagerLaneClientTokenTransport.Mode.pingNonJSON, ManagerLaneOutcome.failed(.badResponse)),
        (.pingMissingResult, .failed(.badResponse)),
        (.pingServerError, .failed(.refused(status: 500, code: "failure"))),
        (.pingUnavailable, .failed(.unavailable)),
        (.pingDisconnected, .failed(.unreachable)),
        (.pingBusy, .failed(.busy(retryAfterSeconds: 1))),
        (.pingThrottle, .failed(.throttled(retryAfterSeconds: 30))),
        (.pingTokenRequired, .failed(.refused(status: 401, code: "token_required"))),
        (.pingOversized, .failed(.badResponse))
    ])
    func failedHeldPingDropsTokenBeforeNextStatus(example: (ManagerLaneClientTokenTransport.Mode, ManagerLaneOutcome)) async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(example.0)
        #expect(await client.status() == example.1)
        let fault = await lane.recorded().last
        #expect(fault?.path == "/mcp")
        #expect(fault?.headers["Authorization"] == "Bearer token-1")
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let afterFault = Array(await lane.recorded().dropFirst(4))
        #expect(afterFault.first?.path == "/manager/auth/start")
        #expect(afterFault.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(afterFault.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
        #expect(afterFault.last?.headers["Authorization"] == "Bearer token-2")
    }
}

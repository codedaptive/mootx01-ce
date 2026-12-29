import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenPingTests {
    @Test func delayedPingFailureDoesNotDropNewToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.pingUnavailable)
        await lane.suspendNextPing(invalid: false)
        var events = await lane.suspended.makeAsyncIterator()
        let oldStatus = Task { await client.status() }
        _ = await events.next()
        await lane.setMode(.normal)
        await lane.release()
        #expect(await oldStatus.value == .failed(.unavailable))
        #expect(await client.connect(password: "password") == .connected)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(7))
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.first?.headers["Authorization"] == "Bearer token-2")
    }
}

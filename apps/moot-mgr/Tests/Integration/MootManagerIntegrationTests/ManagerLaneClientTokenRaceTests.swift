import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenRaceTests {
    @Test func staleInvalidPingDoesNotClearNewToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "old-password") == .connected)
        await lane.suspendNextPing()
        var events = await lane.suspended.makeAsyncIterator()
        let stale = Task { await client.status() }
        _ = await events.next()
        await lane.changeSalt()
        await lane.release()
        #expect(await stale.value == .failed(.credentialStale))
        #expect(await client.connect(password: "new-password") == .connected)
        #expect(await lane.recorded().count == 8)
        #expect(await client.status() == .connected)
        let last = Array(await lane.recorded().dropFirst(8))
        #expect(last.map(\.path) == ["/mcp"])
        #expect(last.first?.headers["Authorization"] == "Bearer token-2")
    }
}

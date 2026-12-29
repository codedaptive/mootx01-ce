import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientLatchTests {
    @Test func automaticCheckSendsNothingAfterRefusedUserFinish() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.setMode(.finishThrottle)
        #expect(await client.statusCheck() == ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        let count = await lane.recorded().count
        #expect(await client.check() == ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        #expect(await lane.recorded().count == count)
    }

    @Test func laterUserStatusRearmsAutomaticCheck() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.setMode(.finishThrottle)
        #expect(await client.statusCheck() == ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        await lane.setMode(.normal)
        #expect(await client.statusCheck() == ManagerLaneCheck(.connected, failedStep: nil, serverVerified: true))
        let count = await lane.recorded().count
        #expect(await client.check() == ManagerLaneCheck(.connected, failedStep: nil, serverVerified: true))
        #expect(await lane.recorded().dropFirst(count).map(\.path) == ["/mcp"])
    }
}

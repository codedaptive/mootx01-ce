import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite struct ManagerLanePingNotificationTests {
    private let lane = managerLaneDispatcher(communityHandler: PingCommunityHandler())

    @Test func managerPingNotificationGetsNoReply() async {
        let response = await lane.handle(JSONRPCRequest(id: nil, method: "ping", params: nil))
        #expect(response == nil)
    }

    @Test func managerPingWithNullIdIsAnswered() async throws {
        let response = try #require(await lane.handle(JSONRPCRequest(id: .null, method: "ping", params: nil)))
        #expect(response == .ok(.null, .object([:])))
    }
}

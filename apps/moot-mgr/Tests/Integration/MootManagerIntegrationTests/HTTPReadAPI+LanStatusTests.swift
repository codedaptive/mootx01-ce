import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct HTTPReadAPILanStatusTests {
    private func api(answering result: String) async -> HTTPReadAPI {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([.response(200, #"{"jsonrpc":"2.0","id":1,"result":"# + result + "}")])
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/lan-status-unused.sqlite")))
        return HTTPReadAPI(manager: manager, port: 0, controlToken: "t", startInstant: Date(timeIntervalSince1970: 0),
                           laneClient: client)
    }

    @Test(arguments: [("lan_refused", "lan_refused"), ("lan-policy-forbidden", "unknown"), ("Private Text", "unknown")])
    func refusalIsItsFilteredCodeOnly(code: String, expected: String) async throws {
        let result = #"{"isError":true,"structuredContent":{"error":{"code":"\#(code)","message":"private message"},"state":"active","endpoint":"https://private.example","authentication":"valid"},"content":[{"type":"text","text":"private text"}]}"#
        let response = await api(answering: result).lanStatusResponse()
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["error": "tool_refused", "refusal": expected] as NSDictionary)
    }

    @Test func stateThatReadsIsTheAnswer() async throws {
        let result = #"{"structuredContent":{"state":"interrupted","reason":"lan-network-unavailable","note":"private"}}"#
        let response = await api(answering: result).lanStatusResponse()
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["state": "interrupted", "reason": "lan-network-unavailable"] as NSDictionary)
    }
}

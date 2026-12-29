import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct HTTPReadAPIObsidianStatusTests {
    private func api(answering result: String) async -> HTTPReadAPI {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([.response(200, #"{"jsonrpc":"2.0","id":1,"result":"# + result + "}")])
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/obsidian-status-unused.sqlite")))
        return HTTPReadAPI(manager: manager, port: 0, controlToken: "t", startInstant: Date(timeIntervalSince1970: 0),
                           laneClient: client)
    }

    @Test(arguments: [("vault_refused", "vault_refused"), ("vault-access-revoked", "unknown"), ("Private Text", "unknown")])
    func refusalIsItsFilteredCodeOnly(code: String, expected: String) async throws {
        let result = #"{"isError":true,"structuredContent":{"error":{"code":"\#(code)","message":"private message"},"state":"idle","checkpointAt":"2026-01-02T03:04:05Z","recordCount":3},"content":[{"type":"text","text":"private text"}]}"#
        let response = await api(answering: result).obsidianStatusResponse()
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["error": "tool_refused", "refusal": expected] as NSDictionary)
    }

    @Test func stateThatDoesNotReadIsBadResponse() async throws {
        let response = await api(answering: #"{"structuredContent":{"state":"new","note":"private"}}"#).obsidianStatusResponse()
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["error": "bad_response"] as NSDictionary)
    }
}

import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerLaneWireRPCTests {
    struct Params: Encodable, Sendable { let name: String; let count: Int }

    @Test func rpcWithoutParamsHasExactShape() throws {
        let request = ManagerLaneWire.rpcRequest(port: 4567, token: "test-token", method: "hosted", params: nil)
        #expect(request.port == 4567)
        #expect(request.path == "/mcp")
        #expect(request.headers == ["Content-Type": "application/json", "Connection": "close", "Authorization": "Bearer test-token"])
        #expect(request.replyLimit == 1_048_576)
        let body = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: Any])
        #expect(Set(body.keys) == Set(["jsonrpc", "id", "method"]))
        #expect(body["jsonrpc"] as? String == "2.0")
        #expect(body["id"] as? Int == 1)
        #expect(body["method"] as? String == "hosted")
    }

    @Test func rpcEncodesParams() throws {
        let request = ManagerLaneWire.rpcRequest(port: 4567, token: "test-token", method: "tools/call", params: Params(name: "abc", count: 7))
        let body = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: Any])
        #expect(Set(body.keys) == Set(["jsonrpc", "id", "method", "params"]))
        #expect(body["jsonrpc"] as? String == "2.0")
        #expect(body["id"] as? Int == 1)
        #expect(body["method"] as? String == "tools/call")
        let params = try #require(body["params"] as? [String: Any])
        #expect(Set(params.keys) == Set(["name", "count"]))
        #expect(params["name"] as? String == "abc")
        #expect(params["count"] as? Int == 7)
    }

    @Test func existingRequestsKeepSmallReplyLimit() {
        let credential = ManagerLaneCredential(salt: Data(repeating: 7, count: 16), iterations: 600_000,
            keys: ManagerLaneSCRAM.keys(saltedPassword: Data(repeating: 42, count: 32)))
        let requests = [
            ManagerLaneWire.setupRequest(port: 1, code: "code", credential: credential),
            ManagerLaneWire.startRequest(port: 1, clientFirst: "first"),
            ManagerLaneWire.finishRequest(port: 1, exchange: "exchange", clientFinal: "final"),
            ManagerLaneWire.pingRequest(port: 1, token: "token")
        ]
        #expect(requests.map(\.replyLimit) == [16_384, 16_384, 16_384, 16_384])
    }
}

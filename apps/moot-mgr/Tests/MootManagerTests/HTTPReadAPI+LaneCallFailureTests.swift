import Foundation
import Testing
@testable import MootManager

@Suite struct HTTPReadAPILaneCallFailureTests {
    @Test(arguments: [String(repeating: "x", count: 5000), "<script>"])
    func unknownRefusalIsFiltered(code: String) throws {
        let response = HTTPReadAPI.laneCallFailureResponse(.lane(.refused(status: 403, code: code)))
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? [String: String])
        #expect(body == ["error": "refused"])
    }

    @Test func knownRefusalPasses() throws {
        let response = HTTPReadAPI.laneCallFailureResponse(.lane(.refused(status: 403, code: "token_invalid")))
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? [String: String])
        #expect(body == ["error": "token_invalid"])
    }

    @Test func rpcErrorIsPreserved() throws {
        let response = HTTPReadAPI.laneCallFailureResponse(.rpcError(code: -32602))
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? [String: String])
        #expect(body == ["error": "rpc_error"])
    }
}

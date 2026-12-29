import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct HTTPReadAPITransferExportScopesTests {
    private func api(answering results: [String]) async -> HTTPReadAPI {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue(results.map { .response(200, #"{"jsonrpc":"2.0","id":1,"result":"# + $0 + "}") })
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/transfer-scopes-unused.sqlite")))
        return HTTPReadAPI(manager: manager, port: 0, controlToken: "t", startInstant: Date(timeIntervalSince1970: 0),
                           laneClient: client)
    }

    private let scopes = #"{"structuredContent":{"scopes":[{"scopeToken":"eligible-all","candidateCount":2,"description":"All currently export-eligible records"}]}}"#

    @Test(arguments: [("transfer_refused", "transfer_refused"), ("policy-refused", "unknown"), ("Private Text", "unknown")])
    func refusalIsItsFilteredCodeOnlyAndClearsTheOffer(code: String, expected: String) async throws {
        let refusal = #"{"isError":true,"structuredContent":{"error":{"code":"\#(code)","message":"private message"},"scopes":[{"scopeToken":"private-scope","candidateCount":1}]},"content":[{"type":"text","text":"private text"}]}"#
        let api = await api(answering: [scopes, refusal])
        let book = await api.transferOffers
        #expect(await api.transferExportScopesResponse().status == 200)
        #expect(book.offers(.exportScopes, "eligible-all"))
        let response = await api.transferExportScopesResponse()
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["error": "tool_refused", "refusal": expected] as NSDictionary)
        #expect(!book.offers(.exportScopes, "eligible-all"))
        #expect(!book.offers(.exportScopes, "private-scope"))
    }

    @Test func scopesThatReadAreTheAnswerAndTheOffer() async throws {
        let api = await api(answering: [scopes])
        let book = await api.transferOffers
        let response = await api.transferExportScopesResponse()
        #expect(response.status == 200)
        #expect(book.offers(.exportScopes, "eligible-all"))
        #expect(!book.offers(.exportScopes, "other"))
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? NSDictionary)
        #expect(body == ["scopes": [["scopeToken": "eligible-all", "candidateCount": 2,
                                     "description": "All currently export-eligible records"]]] as NSDictionary)
    }
}

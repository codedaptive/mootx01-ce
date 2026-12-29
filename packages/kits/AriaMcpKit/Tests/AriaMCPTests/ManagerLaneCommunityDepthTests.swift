import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite struct ManagerLaneCommunityDepthTests {
    private let lane = managerLaneDispatcher(communityHandler: DeepCommunityHandler())

    @Test(arguments: ["inputSchema", "outputSchema", "annotations"])
    func authenticatedListListsACommunityToolNested130LevelsUnchanged(field: String) async throws {
        let response = try #require(await lane.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/list", params: .object([:]))))
        guard case .result(let result) = response.payload else {
            Issue.record("tools/list failed: \(response)")
            return
        }
        let tools = try #require(result.objectValue?["tools"]?.arrayValue)
        let names = tools.compactMap { $0.objectValue?["name"]?.stringValue }
        #expect(names.contains("moot_community_probe"))
        let deep = try #require(tools.first { $0.objectValue?["name"]?.stringValue == "moot_community_deep" })
        #expect(deep.objectValue?[field] == nestedArrays(levels: 130, leaf: .string(field)))
    }

    @Test func authenticatedCallReturnsACommunityResultNested130LevelsUnchanged() async throws {
        let response = try #require(await lane.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object(["name": .string("moot_community_probe"), "arguments": .object([:])]))))
        let deep = String(repeating: "[", count: 130) + "null" + String(repeating: "]", count: 130)
        let encoded = String(decoding: try response.encoded(), as: UTF8.self)
        #expect(encoded == #"{"jsonrpc":"2.0","id":1,"result":"# + deep + "}")
    }
}

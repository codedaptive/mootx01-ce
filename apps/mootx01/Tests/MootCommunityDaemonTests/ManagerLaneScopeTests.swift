import AriaMCPWire
import Testing
@testable import MootCommunityDaemon
import ServingLib

@Suite struct ManagerLaneScopeTests {
    private func admits(_ method: String, name: String? = nil) -> Bool {
        let params: JSONValue? = name.map { .object(["name": .string($0)]) }
        let request = JSONRPCRequest(id: .integer(1), method: method, params: params)
        return ManagerLaneScope.admits(request) {
            ["moot_community_status", "moot_community_capture", "moot_community_capture_choices"].contains($0)
        }
    }

    @Test func ping() { #expect(admits("ping")) }
    @Test func hostedEstates() { #expect(admits("mootx01/host/hosted-estates")) }
    @Test func communityTool() { #expect(admits("tools/call", name: "moot_community_status")) }
    @Test(arguments: ["moot_memory_search", "moot_lens_contradiction", "moot_fact_search",
                      "moot_review_tunnel", "moot_review_fact", "moot_connection_proposals"])
    func providerTool(_ name: String) { #expect(admits("tools/call", name: name)) }
    @Test(arguments: ["moot_community_capture", "moot_community_capture_choices"])
    func refusedCaptureTool(_ name: String) { #expect(!admits("tools/call", name: name)) }
    @Test func toolsList() { #expect(!admits("tools/list")) }
    @Test func initialize() { #expect(!admits("initialize")) }
    @Test func toolsCallWithoutName() { #expect(!admits("tools/call")) }
    @Test func unknownTool() { #expect(!admits("tools/call", name: "unknown_tool")) }
}

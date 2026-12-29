import Foundation
import Testing
@testable import MootManager

@Suite struct LaneLanIntegrationTests {
    private let routes = [("GET", "/api/lane/lan"), ("GET", "/api/lane/lan/policy"), ("POST", "/api/lane/lan/start"), ("POST", "/api/lane/lan/stop"), ("POST", "/api/lane/lan/refresh-eligibility")]

    @Test func authorizationOriginAndBodiesGateEveryRoute() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let missing = try await loopbackHTTP(port: api.boundPort(), method: method, path: path)
            #expect(missing.status == 401)
            let foreign = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization": "Bearer \(LaneEstateRouteTestSupport.token)", "Origin": "https://evil.example"])
            #expect(foreign.status == 403)
            if method == "POST" {
                let bad = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"extra":"x"}"#.utf8))
                #expect(bad.status == 400)
                #expect(try LaneEstateRouteTestSupport.object(bad) == ["error":"invalid_request"] as NSDictionary)
            }
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
    }

    @Test func toolsReceiveExactArgumentsAndWritesUseRequestAction() async throws {
        let cases = [
            ("GET", "/api/lane/lan", "moot_community_lan_status", #"{"state":"stopped"}"#, #"{"state":"stopped"}"#),
            ("GET", "/api/lane/lan/policy", "moot_community_lan_policy", #"{"eligibleCount":2,"ineligibleCount":1,"policyDescription":"policy"}"#, #"{"eligibleCount":2,"ineligibleCount":1,"policyDescription":"policy"}"#),
            ("POST", "/api/lane/lan/start", "moot_community_lan_start", "{}", #"{"action":"start"}"#),
            ("POST", "/api/lane/lan/stop", "moot_community_lan_stop", "{}", #"{"action":"stop"}"#),
            ("POST", "/api/lane/lan/refresh-eligibility", "moot_community_lan_refresh_eligibility", "{}", #"{"action":"refresh-eligibility"}"#)
        ]
        for (method, path, tool, state, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.communityResult(state: state))
            try await api.start()
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: Data("{}".utf8))
            #expect(response.status == 200)
            let object = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
            #expect(try LaneEstateRouteTestSupport.object(response) == object)
            let calls = try await LaneEstateRouteTestSupport.calls(transport)
            #expect(calls.count == 1)
            #expect(calls.last?["params"] as? NSDictionary == ["name":tool, "arguments": [:]] as NSDictionary)
            await api.stop()
        }
    }
}

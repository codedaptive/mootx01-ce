// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneRecallReviewIntegrationTests {
    private let token = "test-control-token"
    private let id = "abcdef12-1234-5678-9abc-def012345678"
    private let provider: NSDictionary = ["contract_version":"1.3.0", "aria_supported_version":"v2", "capability_digest":"071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"]

    private func makeAPI(_ transport: LaneRouteSeamTransport) -> (HTTPReadAPI, ManagerLaneClient) {
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/recall-seam-unused.sqlite")))
        return (HTTPReadAPI(manager: manager, port: 0, controlToken: token, startInstant: Date(timeIntervalSince1970: 0), laneClient: client), client)
    }

    private func object(_ response: LoopbackHTTPResponse) throws -> NSDictionary {
        try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? NSDictionary)
    }

    private func toolCalls(_ transport: LaneRouteSeamTransport) async throws -> [NSDictionary] {
        try await transport.recorded().filter { $0.path == "/mcp" }.compactMap {
            let body = try #require(JSONSerialization.jsonObject(with: $0.body) as? NSDictionary)
            return body["method"] as? String == "tools/call" ? body : nil
        }
    }

    @Test func everyRouteRequiresBearer() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in [("GET","/api/lane/recall?q=x"), ("GET","/api/lane/contradictions"), ("GET","/api/lane/facts"), ("POST","/api/lane/facts/review"), ("GET","/api/lane/proposals"), ("POST","/api/lane/proposals/review")] {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path)
            #expect(response.status == 401)
            #expect(try object(response) == ["error":"unauthorized"] as NSDictionary)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func foreignOriginRejectsGetAndPost() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in [("GET","/api/lane/recall?q=x"), ("POST","/api/lane/facts/review")] {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization":"Bearer \(token)", "Origin":"https://evil.example"])
            #expect(response.status == 403)
            #expect(try object(response) == ["error":"forbidden_origin"] as NSDictionary)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func getRoutesReturnRowsAndMakeOneCall() async throws {
        let cases: [(String, String, String, String, NSDictionary, NSDictionary)] = [
            ("/api/lane/recall?q=needle&estate=ignored", "moot_memory_search", #"{"results":[{"memory_id":"m","event_time":"t","score":0.5}]}"#, "reply", ["query":"needle"], ["reply":"reply","results":[["memoryId":"m","eventTime":"t","score":0.5]]]),
            ("/api/lane/contradictions", "moot_lens_contradiction", #"{"contradictsTunnels":[{"id":"t","lifecycle":"active"}],"conflictingFacts":[],"totalContradictionCount":1,"totalConflictingFactGroupCount":0,"withheldContradictionCount":0,"withheldConflictingFactGroupCount":0}"#, "", [:], ["tunnels":[["id":"t","lifecycle":"active"]],"conflictingFacts":[],"totalContradictionCount":1,"totalConflictingFactGroupCount":0,"withheldContradictionCount":0,"withheldConflictingFactGroupCount":0]),
            ("/api/lane/facts", "moot_fact_search", #"{"facts":[{"fact_id":"f","subject":"s","predicate":"p","object":"o","event_time":"t","provisional":true}]}"#, "", ["filter":"provisional","limit":500], ["facts":[["factId":"f","subject":"s","predicate":"p","object":"o","eventTime":"t"]],"complete":true]),
            ("/api/lane/proposals", "moot_connection_proposals", #"{"edges":[{"tunnel_id":"t","kind":"k","lifecycle":"proposed"}]}"#, "", ["limit":500], ["edges":[["tunnelId":"t","kind":"k","lifecycle":"proposed"]],"complete":true])
        ]
        for (path, name, data, reply, arguments, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.toolResult(data: data, reply: reply))
            try await api.start()
            let response = try await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization":"Bearer \(token)"])
            #expect(response.status == 200)
            #expect(try object(response) == expected)
            let calls = try await toolCalls(transport)
            #expect(calls.count == 1)
            let call = try #require(calls.first)
            #expect(call["params"] as? NSDictionary == ["name":name,"arguments":arguments,"first_party_provider":provider] as NSDictionary)
            await api.stop()
        }
    }

    @Test func postRoutesMakeOneExactCallAndReturnOutcome() async throws {
        let cases: [(String, String, String, String, String, NSDictionary)] = [
            ("/api/lane/facts/review", "moot_review_fact", "fact_id", "decline", #"{"fact_id":"00000000-0000-0000-0000-000000000000","decision":"accept","extra":"drop"}"#, ["factId":"abcdef12-1234-5678-9abc-def012345678","decision":"decline"]),
            ("/api/lane/proposals/review", "moot_review_tunnel", "tunnel_id", "reject", #"{}"#, ["tunnelId":"abcdef12-1234-5678-9abc-def012345678","decision":"reject"])
        ]
        for (path, name, idKey, decision, data, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.toolResult(data: data, reply: ""))
            try await api.start()
            let request = try JSONSerialization.data(withJSONObject: ["id":id, "decision":decision])
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: ["Authorization":"Bearer \(token)"], body: request)
            #expect(response.status == 200)
            #expect(try object(response) == expected)
            let calls = try await toolCalls(transport)
            #expect(calls.count == 1)
            let call = try #require(calls.first)
            #expect(call["params"] as? NSDictionary == ["name":name,"arguments":[idKey:id,"decision":decision],"first_party_provider":provider] as NSDictionary)
            await api.stop()
        }
    }

    @Test func envelopeOnlyReviewReplyAnswersFromRequest() async throws {
        let cases: [(String, String, NSDictionary)] = [
            ("/api/lane/facts/review", "accept", ["factId":id,"decision":"accept"])
        ]
        for (path, decision, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.toolResult(data: "{}", reply: ""))
            try await api.start()
            let request = try JSONSerialization.data(withJSONObject: ["id":id, "decision":decision])
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: ["Authorization":"Bearer \(token)"], body: request)
            #expect(response.status == 200)
            #expect(try object(response) == expected)
            #expect(try await toolCalls(transport).count == 1)
            await api.stop()
        }
    }

    @Test func invalidRequestsNeverCallLane() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(token)"]
        for path in ["/api/lane/recall", "/api/lane/recall?q=%20%20", "/api/lane/recall?q=" + String(repeating:"a", count:1001)] {
            let response = try await loopbackHTTP(port: api.boundPort(), path: path, headers: headers)
            #expect(response.status == 400)
            #expect(try object(response) == ["error":"invalid_request"] as NSDictionary)
        }
        for path in ["/api/lane/facts/review", "/api/lane/proposals/review"] {
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: headers, body: Data(#"{"id":"bad","decision":"accept"}"#.utf8))
            #expect(response.status == 400)
            #expect(try object(response) == ["error":"invalid_request"] as NSDictionary)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func methodAndPathErrorsDoNotCallLane() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(token)"]
        let wrongMethod = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/recall", headers: headers)
        #expect(wrongMethod.status == 405)
        let unknown = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/no-such-route", headers: headers)
        #expect(unknown.status == 404)
        #expect(await transport.recorded().isEmpty)
    }

    @Test func toolRefusalNeverLeaksMessage() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private refusal message"))
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/facts", headers: ["Authorization":"Bearer \(token)"])
        #expect(response.status == 502)
        #expect(try object(response) == ["error":"tool_refused", "refusal":"denied"] as NSDictionary)
        #expect(!response.body.contains("private refusal message"))
        #expect(try await toolCalls(transport).count == 1)
    }

    @Test func laneFailureUsesSharedMapping() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.notInScope)
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/facts", headers: ["Authorization":"Bearer \(token)"])
        #expect(response.status == 502)
        #expect(try object(response) == ["error":"not_in_scope"] as NSDictionary)
        #expect(try await toolCalls(transport).count == 1)
    }

    @Test func malformedToolResultIsBadResponse() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.toolResult(data: "[]", reply: ""))
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/facts", headers: ["Authorization":"Bearer \(token)"])
        #expect(response.status == 502)
        #expect(try object(response) == ["error":"bad_response"] as NSDictionary)
        #expect(try await toolCalls(transport).count == 1)
    }

    @Test func proposalAcceptForwardsOneCallAndAnswersFromRequest() async throws {
        let cases: [(requestID: String, data: String, expectedTunnelId: String, expected: NSDictionary)] = [
            ("11111111-1111-4111-8111-111111111111", #"{}"#, "11111111-1111-4111-8111-111111111111", ["tunnelId":"11111111-1111-4111-8111-111111111111","decision":"accept"]),
            ("abcdef12-1234-5678-9abc-def012345678", #"{"tunnel_id":"99999999-8888-7777-6666-555555555555","withdrawn":true,"contested":true}"#, "abcdef12-1234-5678-9abc-def012345678", ["tunnelId":"abcdef12-1234-5678-9abc-def012345678","decision":"accept"]),
            ("ABCDEF12-0000-4000-8000-0000000000AA", #"{}"#, "abcdef12-0000-4000-8000-0000000000aa", ["tunnelId":"abcdef12-0000-4000-8000-0000000000aa","decision":"accept"])
        ]
        for (requestID, data, expectedTunnelId, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.toolResult(data: data, reply: ""))
            try await api.start()
            defer { Task { await api.stop() } }
            let body = try JSONSerialization.data(withJSONObject: ["id":requestID,"decision":"accept"])
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/proposals/review", headers: ["Authorization":"Bearer \(token)"], body: body)
            #expect(response.status == 200)
            #expect(try object(response) == expected)
            let calls = try await toolCalls(transport)
            #expect(calls.count == 1)
            let call = try #require(calls.first)
            #expect(call["params"] as? NSDictionary == ["name":"moot_review_tunnel","arguments":["tunnel_id":expectedTunnelId,"decision":"accept"],"first_party_provider":provider] as NSDictionary)
        }
    }
}

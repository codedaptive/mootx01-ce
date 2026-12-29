// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneEstateSetupIntegrationTests {
    private let id = "abcdef12-1234-5678-9abc-def012345678"
    private let offered = #"{"state":"missingKey","estate":{"id":"estate","name":"Home","schemaVersion":"1.1"},"choices":[{"id":"restore-last-good","title":"Restore","consequence":"Loss","isDestructive":true}]}"#
    private let routes = [("GET", "/api/lane/estate"), ("POST", "/api/lane/estate/create"), ("POST", "/api/lane/estate/open"), ("POST", "/api/lane/estate/migrate"), ("POST", "/api/lane/estate/recover"), ("POST", "/api/lane/estate/cancel")]

    @Test func routesRequireBearer() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path)
            #expect(response.status == 401)
            #expect(try LaneEstateRouteTestSupport.object(response) == ["error":"unauthorized"] as NSDictionary)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func routesRejectForeignOrigin() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)", "Origin":"https://evil.example"])
            #expect(response.status == 403)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func eachRouteCallsExactCommunityTool() async throws {
        let cases: [(String, String, String, String, NSDictionary, NSDictionary)] = [
            ("GET", "/api/lane/estate", "moot_community_estate_inspect", "", [:], ["state":"checking"]),
            ("POST", "/api/lane/estate/create", "moot_community_estate_create", #"{"name":"Home"}"#, ["name":"Home"], ["action":"create","target":"Home","lifecycle":["state":"checking"]]),
            ("POST", "/api/lane/estate/open", "moot_community_estate_open", #"{"estateID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["estateID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"open","target":"abcdef12-1234-5678-9abc-def012345678","lifecycle":["state":"checking"]]),
            ("POST", "/api/lane/estate/migrate", "moot_community_estate_migrate", #"{"planID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["planID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"migrate","target":"abcdef12-1234-5678-9abc-def012345678","lifecycle":["state":"checking"]]),
            ("POST", "/api/lane/estate/recover", "moot_community_estate_recover", #"{"choiceID":"restore-last-good"}"#, ["choiceID":"restore-last-good"], ["action":"recover","target":"restore-last-good","lifecycle":["state":"checking"]]),
            ("POST", "/api/lane/estate/cancel", "moot_community_estate_cancel", #"{"operationID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#, ["operationID":"abcdef12-1234-5678-9abc-def012345678"], ["action":"cancel","target":"abcdef12-1234-5678-9abc-def012345678","lifecycle":["state":"checking"]])
        ]
        for (method, path, name, body, arguments, expected) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            try await api.start()
            let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
            if path.hasSuffix("/recover") {
                await transport.setAnswer(.communityResult(state: offered))
                let inspect = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
                #expect(inspect.status == 200)
            }
            if path.hasSuffix("/migrate") {
                await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.plan("ABCDEF12-1234-5678-9ABC-DEF012345678")))
                let inspect = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
                #expect(inspect.status == 200)
            }
            let before = try await LaneEstateRouteTestSupport.calls(transport).count
            await transport.setAnswer(.communityResult(state: #"{"state":"checking"}"#))
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: headers, body: Data(body.utf8))
            #expect(response.status == 200)
            #expect(try LaneEstateRouteTestSupport.object(response) == expected)
            let recorded = try await LaneEstateRouteTestSupport.calls(transport)
            #expect(recorded.count == before + 1)
            let call = try #require(recorded.last)
            #expect(call["params"] as? NSDictionary == ["name":name,"arguments":arguments] as NSDictionary)
            await api.stop()
        }
    }

    @Test func invalidBodiesNeverCallLane() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let cases = [("create", "[]"), ("create", #"{"name":""}"#), ("create", #"{"name":"   "}"#), ("create", #"{"name":7}"#), ("create", #"{"name":"Home","extra":1}"#), ("create", "{\"name\":\"" + String(repeating: "é", count: 129) + "\"}"), ("open", #"{"estateID":"bad"}"#), ("migrate", #"{"planID":"bad"}"#), ("recover", #"{"choiceID":""}"#), ("cancel", #"{"operationID":"bad"}"#)]
        for (path, body) in cases {
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/" + path, headers: headers, body: Data(body.utf8))
            #expect(response.status == 400)
            #expect(try LaneEstateRouteTestSupport.object(response) == ["error":"invalid_request"] as NSDictionary)
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func recoveryRequiresLatestOfferedChoice() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        let path = "/api/lane/estate/recover"
        let first = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: headers, body: Data(#"{"choiceID":"restore-last-good"}"#.utf8))
        #expect(first.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(first) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
        await transport.setAnswer(.communityResult(state: offered))
        let inspect = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(inspect.status == 200)
        let rejected = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: headers, body: Data(#"{"choiceID":"other"}"#.utf8))
        #expect(rejected.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(rejected) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
        await transport.setAnswer(.communityResult(state: #"{"state":"blocked","reason":"authority-insufficient"}"#))
        let accepted = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: headers, body: Data(#"{"choiceID":"restore-last-good"}"#.utf8))
        #expect(accepted.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(accepted) == ["action":"recover", "target":"restore-last-good", "lifecycle":["state":"blocked", "reason":"authority-insufficient"]] as NSDictionary)
        let recorded = try await LaneEstateRouteTestSupport.calls(transport)
        #expect(recorded.count == 2)
        #expect(recorded.last?["params"] as? NSDictionary == ["name":"moot_community_estate_recover", "arguments":["choiceID":"restore-last-good"]] as NSDictionary)
    }

    @Test func migrateBlockedReplyIsSuccessfulLifecycle() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: LaneEstateRouteTestSupport.plan("ABCDEF12-1234-5678-9ABC-DEF012345678")))
        try await api.start()
        defer { Task { await api.stop() } }
        let inspect = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"])
        #expect(inspect.status == 200)
        await transport.setAnswer(.communityResult(state: #"{"state":"blocked","reason":"migration-interrupted"}"#))
        let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/migrate", headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"], body: Data(#"{"planID":"ABCDEF12-1234-5678-9ABC-DEF012345678"}"#.utf8))
        #expect(response.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["action":"migrate","target":id,"lifecycle":["state":"blocked","reason":"migration-interrupted"]] as NSDictionary)
        let recorded = try await LaneEstateRouteTestSupport.calls(transport)
        #expect(recorded.count == 2)
        #expect(recorded.last?["params"] as? NSDictionary == ["name":"moot_community_estate_migrate", "arguments":["planID":id]] as NSDictionary)
    }

    @Test func envelopeOnlyWriteOmitsLifecycle() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: nil))
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/estate/create", headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"], body: Data(#"{"name":"Home"}"#.utf8))
        #expect(response.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["action":"create","target":"Home"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
    }

    @Test func refusalAndRPCErrorAreMapped() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private"))
        let refused = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(refused.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(refused) == ["error":"tool_refused","refusal":"denied"] as NSDictionary)
        await transport.setAnswer(.rpcError(code: -32602))
        let rpc = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate", headers: headers)
        #expect(rpc.status == 502)
        #expect(try LaneEstateRouteTestSupport.object(rpc) == ["error":"rpc_error"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 2)
    }

    @Test func knownPathsRejectWrongMethodAndUnknownPathIs404() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = LaneEstateRouteTestSupport.makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let headers = ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)"]
        for (method, path) in routes {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method == "GET" ? "POST" : "GET", path: path, headers: headers)
            #expect(response.status == 405)
        }
        let unknown = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/estate/unknown", headers: headers)
        #expect(unknown.status == 404)
        #expect(await transport.recorded().isEmpty)
    }
}

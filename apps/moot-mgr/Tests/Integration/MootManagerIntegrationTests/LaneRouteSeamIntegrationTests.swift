import Foundation
import Testing
@testable import MootManager

@Suite struct LaneRouteSeamIntegrationTests {
    private let token = "test-control-token"
    private let path = "/api/lane/hosted-estates"

    private struct Listing: Decodable, Equatable {
        struct Entry: Decodable, Equatable {
            let estateUUID: String
            let estateName: String
            let kind: String
            let backend: String
            let mountState: String
            let dutyState: String
            let isDefault: Bool
        }
        let estates: [Entry]
    }

    private func makeAPI(_ transport: LaneRouteSeamTransport, token: String = "test-control-token") -> (HTTPReadAPI, ManagerLaneClient) {
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/lane-seam-unused.sqlite")))
        return (HTTPReadAPI(manager: manager, port: 0, controlToken: token, startInstant: Date(timeIntervalSince1970: 0), laneClient: client), client)
    }

    private func expectError(_ response: LoopbackHTTPResponse, status: Int, code: String) throws {
        #expect(response.status == status)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: String])
        #expect(body == ["error": code])
    }

    @Test func missingAndWrongBearerAreRejectedBeforeRouting() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let port = await api.boundPort()
        for (method, route, headers) in [("GET", path, [:]), ("GET", path, ["Authorization": "Bearer wrong-control-toke"]), ("POST", path, [:]), ("POST", path, ["Authorization": "Bearer wrong-control-toke"]), ("GET", "/api/lane/nope", [:]), ("GET", "/api/lane/nope", ["Authorization": "Bearer wrong-control-toke"])] {
            try expectError(await loopbackHTTP(port: port, method: method, path: route, headers: headers), status: 401, code: "unauthorized")
        }
        #expect(await transport.recorded().isEmpty)
    }

    @Test func shortConfiguredTokenCannotAuthorize() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport, token: "short")
        try await api.start()
        defer { Task { await api.stop() } }
        try expectError(await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer short"]), status: 401, code: "unauthorized")
        #expect(await transport.recorded().isEmpty)
    }

    @Test func authorizedListingCallsLaneAndPreservesFields() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        let before = await transport.recorded().count
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer \(token)"])
        #expect(response.status == 200)
        let listing = try JSONDecoder().decode(Listing.self, from: Data(response.body.utf8))
        #expect(listing == Listing(estates: [
            .init(estateUUID: "estate-1", estateName: "Home", kind: "personal", backend: "sqlite", mountState: "mounted", dutyState: "running", isDefault: true),
            .init(estateUUID: "estate-2", estateName: "Work", kind: "shared", backend: "postgres", mountState: "frozen", dutyState: "stopped", isDefault: false)
        ]))
        let requests = await transport.recorded()
        #expect(requests.count == before + 1)
        let last = try #require(requests.last)
        #expect(last.path == "/mcp")
        let body = try #require(JSONSerialization.jsonObject(with: last.body) as? [String: Any])
        #expect(body["method"] as? String == "mootx01/host/hosted-estates")
        #expect(body["params"] == nil)
    }

    @Test func foreignOriginPrecedesAuthorizationAndLaneCall() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        try expectError(await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer \(token)", "Origin": "http://evil.example"]), status: 403, code: "forbidden_origin")
        #expect(await transport.recorded().isEmpty)
    }

    @Test func unknownPathAndWrongMethodDoNotCallLane() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let port = await api.boundPort()
        let headers = ["Authorization": "Bearer \(token)"]
        try expectError(await loopbackHTTP(port: port, path: "/api/lane/nope", headers: headers), status: 404, code: "not_found")
        try expectError(await loopbackHTTP(port: port, method: "POST", path: path, headers: headers), status: 405, code: "method_not_allowed")
        #expect(await transport.recorded().isEmpty)
    }

    @Test func noCredentialReportsNeedsPasswordWithoutSending() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        try expectError(await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer \(token)"]), status: 502, code: "needs_password")
        #expect(await transport.recorded().isEmpty)
    }

    @Test(arguments: [LaneRouteSeamTransport.Answer.notInScope, .malformed])
    func laneFailureAndInvalidListingBecomeBadGateway(answer: LaneRouteSeamTransport.Answer) async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(answer)
        try await api.start()
        defer { Task { await api.stop() } }
        let code = answer == .notInScope ? "not_in_scope" : "bad_response"
        try expectError(await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer \(token)"]), status: 502, code: code)
    }

    @Test func throttlingIncludesRetryAfter() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.throttled)
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: path, headers: ["Authorization": "Bearer \(token)"])
        #expect(response.status == 502)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(Set(body.keys) == ["error", "retryAfterSeconds"])
        #expect(body["error"] as? String == "throttled")
        #expect(body["retryAfterSeconds"] as? Int == 30)
    }

    @Test func exactLaneStatusRemainsUnauthenticated() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, _) = makeAPI(transport)
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane")
        #expect(response.status == 200)
        #expect(await transport.recorded().isEmpty)
    }
}

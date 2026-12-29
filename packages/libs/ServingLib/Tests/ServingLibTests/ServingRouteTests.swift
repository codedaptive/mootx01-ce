import Foundation
import Testing
import LoopbackHTTP
import ServingLib
import ServingLibTestSupport

private struct FixedRoutes: ServingHostRoutes {
    func get(_ request: HTTPRequest) async -> HTTPResponse? {
        request.path == "/api/known" ? HTTPResponse(status: 200, body: Data("known".utf8)) : nil
    }

    func post(_ request: HTTPRequest) async -> HTTPResponse? {
        request.path == "/api/control" ? HTTPResponse(status: 204) : nil
    }
}

private struct SilentLogger: ServingLogger {
    func log(_ message: String) {}
}

@Suite("Serving route")
struct ServingRouteTests {

    @Test(arguments: servingRouteRows)
    func routeServingRequestAnswersFixedBodies(row: ServingRouteRow) async {
        let handler = RecordingHandler()
        let response = await route(row.method, row.path, row.headers, row.body, handler)
        #expect(response.status == row.status)
        #expect(response.headers == row.responseHeaders)
        #expect(String(decoding: response.body, as: UTF8.self) == row.responseBody)
        #expect(await handler.received.count == row.handled)
    }

    @Test(arguments: [
        ("dispatched request", servingRouteToolsList, [:] as [String: String],
         #"{"jsonrpc":"2.0","id":9,"result":{"method":"tools/list"}}"#),
        ("loopback origin", servingRouteToolsList, ["origin": "http://127.0.0.1:4242"],
         #"{"jsonrpc":"2.0","id":9,"result":{"method":"tools/list"}}"#),
    ])
    func routeServingRequestAnswersJSONRPC(name: String, body: String, headers: [String: String], expected: String) async throws {
        let response = await route("POST", "/", headers, body, RecordingHandler())
        #expect(response.status == 200, "\(name)")
        #expect(response.headers == servingRouteJSONHeaders, "\(name)")
        #expect(try JSONValue.parse(response.body) == JSONValue.parse(Data(expected.utf8)), "\(name)")
    }

    @Test(arguments: [
        ("/mcp/first-party", true), ("/mcp/first-party/session/establish", true), ("/mcp/first-party?x=1", true),
        ("/mcp/first-partyX", false), ("/mcp", false), ("/", false),
    ])
    func isFirstPartyTargetMatchesPathSegments(target: String, expected: Bool) {
        #expect(isFirstPartyTarget(target, profile: .mootx01) == expected)
    }

    @Test(arguments: preRoutingRefusalRows)
    func preRoutingRefusalAnswersInOrder(row: PreRoutingRefusalRow) {
        let request = HTTPRequest(method: row.method, path: row.path, query: "", headers: row.headers, body: Data())
        let refusal = preRoutingRefusal(request, profile: .mootx01)
        #expect(refusal?.status == row.status)
        #expect(refusal?.headers == row.status.map { _ in servingRouteJSONHeaders })
        #expect(refusal.map { String(decoding: $0.body, as: UTF8.self) } == row.body)
    }

    private func route(
        _ method: String, _ path: String, _ headers: [String: String], _ body: String, _ handler: RecordingHandler
    ) async -> HTTPResponse {
        let request = HTTPRequest(method: method, path: path, query: "", headers: headers, body: Data(body.utf8))
        return await routeServingRequest(
            request, profile: .mootx01, handler: handler, hostRoutes: FixedRoutes(), logger: SilentLogger()
        )
    }
}

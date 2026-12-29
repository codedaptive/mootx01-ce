import Testing
import Foundation
import LoopbackHTTP
@testable import AriaMCP

@Suite("HTTP transport", .serialized)
struct HTTPServerTests {

    @Test(arguments: [
        ("GET", "/api/events", "", ["accept": "text/event-stream"], true),
        ("GET", "/api/events", "stream=1", [:], true),
        ("GET", "/api/events", "", [:], false),
        ("POST", "/api/events", "", ["accept": "text/event-stream"], false),
        ("GET", "/api/graph", "", ["accept": "text/event-stream"], false),
        ("POST", "/mcp", "", [:], false),
    ])
    func isEventStreamRequestMatchesOnlySseGet(testCase: (String, String, String, [String: String], Bool)) {
        let (method, path, query, headers, expected) = testCase
        let request = HTTPRequest(method: method, path: path, query: query, headers: headers, body: Data())
        #expect(HTTPServer.isEventStreamRequest(request) == expected)
    }
}

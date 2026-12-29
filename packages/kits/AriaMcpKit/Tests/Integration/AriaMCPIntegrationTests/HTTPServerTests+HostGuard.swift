import Testing
import Foundation
import GeniusLocusKit
import ServingLib
import LoopbackHTTP
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension HTTPServerTests {

    private static let foreignPost = "POST /mcp HTTP/1.1\r\nHost: evil.example\r\nContent-Length: 0\r\n\r\n"

    @Test(arguments: [
        ("GET", "/api/graph"), ("POST", "/mcp"), ("PUT", "/mcp"), ("DELETE", "/mcp"),
        ("OPTIONS", "/mcp"), ("GET", "/api/events")
    ], ["evil.example", "[::1]evil", "localhost:000001", "localhost:abc"])
    func httpForeignHostIsRefusedBeforeTheBody(route: (String, String), host: String) async throws {
        let (method, path) = route
        let (port, stop) = try startServing(try await makeDispatcher())
        defer { stop() }
        let raw = "\(method) \(path) HTTP/1.1\r\nHost: \(host)\r\nAccept: text/event-stream\r\nContent-Length: 1048576\r\n\r\n"
        let (response, eof) = try hostGuardSocketRequest(port: port, request: Data(raw.utf8))
        let text = String(decoding: response, as: UTF8.self)
        #expect(text.hasPrefix("HTTP/1.1 421"))
        #expect(eof)
        #expect(text.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") == #"{"error":"misdirected_request"}"#)
    }

    @Test func httpForeignHostRefusalSurvivesUnreadBody() async throws {
        let (port, stop) = try startServing(try await makeDispatcher())
        defer { stop() }
        var request = Data("POST /mcp HTTP/1.1\r\nHost: evil.example\r\nContent-Length: 1048576\r\n\r\n".utf8)
        request.append(Data(repeating: 65, count: 65536))
        let (response, eof) = try hostGuardSocketRequest(port: port, request: request)
        let text = String(decoding: response, as: UTF8.self)
        #expect(text.hasPrefix("HTTP/1.1 421"))
        #expect(eof)
        #expect(text.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") == #"{"error":"misdirected_request"}"#)
    }

    @Test func httpTrailingCRHostIsClosedWithoutReply() async throws {
        let (port, stop) = try startServing(try await makeDispatcher())
        defer { stop() }
        let raw = "GET /api/graph HTTP/1.1\r\nHost: localhost\r\r\nContent-Length: 0\r\n\r\n"
        let (response, eof) = try hostGuardSocketRequest(port: port, request: Data(raw.utf8))
        #expect(response.isEmpty)
        #expect(eof)
    }

    @Test func httpNonSseMisdirectedHostCountsOnce() async throws {
        try await #expect(processExitsWith: .success) {
            let suite = HTTPServerTests()
            let (port, stop) = try suite.startServing(try await suite.makeDispatcher())
            defer { stop() }
            let before4xx = global4xxCounter.load(ordering: .relaxed)
            let beforeRPC = globalRPCCounter.load(ordering: .relaxed)
            let response = try #require(suite.rawSocketRequest(port: port, rawRequest: Self.foreignPost))
            #expect(String(decoding: response, as: UTF8.self).hasPrefix("HTTP/1.1 421"))
            #expect(global4xxCounter.load(ordering: .relaxed) == before4xx + 1)
            #expect(globalRPCCounter.load(ordering: .relaxed) == beforeRPC + 1)
            let sse = "GET /api/events HTTP/1.1\r\nHost: evil.example\r\nAccept: text/event-stream\r\nContent-Length: 0\r\n\r\n"
            let sseResponse = try #require(suite.rawSocketRequest(port: port, rawRequest: sse))
            #expect(String(decoding: sseResponse, as: UTF8.self).hasPrefix("HTTP/1.1 421"))
            #expect(global4xxCounter.load(ordering: .relaxed) == before4xx + 1)
            #expect(globalRPCCounter.load(ordering: .relaxed) == beforeRPC + 1)
        }
    }

    @Test(arguments: [("GET", "/api/graph"), ("POST", "/mcp"), ("GET", "/api/events")])
    func httpBadHostWinsOverBadOrigin(method: String, path: String) async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }
        let body = method == "POST" ? #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"# : ""
        let raw = "\(method) \(path) HTTP/1.1\r\nHost: evil.example\r\nOrigin: http://evil.example\r\nAccept: text/event-stream\r\nContent-Type: application/json\r\nContent-Length: \(body.utf8.count)\r\n\r\n\(body)"
        let response = try #require(rawSocketRequest(port: port, rawRequest: raw))
        let text = try #require(String(data: response, encoding: .utf8))
        #expect(text.hasPrefix("HTTP/1.1 421"), "\(method) \(path): \(text)")
    }

    /// GET /api/graph with a loopback Host must succeed (200), not be blocked.
    @Test func httpGetWithLoopbackHostSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let raw = "GET /api/graph HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n"
        let resp = try #require(rawSocketRequest(port: port, rawRequest: raw))
        let text = String(data: resp, encoding: .utf8) ?? ""
        #expect(text.hasPrefix("HTTP/1.1 200"),
                "GET /api/graph with loopback Host must return 200; got: \(text.prefix(40))")
    }

    @Test func httpGetLatticeOmitsUnclassifiedSentinel() async throws {
        let fixture = try await makeDispatcherWithEstate()

        _ = try await fixture.kit.capture(fixture.handle, CaptureFrame(
            content: "git status\nrm .git/index.lock",
            channel: .importedFile,
            room: "http-lattice",
            latticeAnchor: .udc("000"),
            addedBy: "http-tests",
            embeddingModelID: "test-model"
        ), now: fixtureCaptureInstant)
        _ = try await fixture.kit.capture(fixture.handle, CaptureFrame(
            content: "computing systems and data processing",
            channel: .importedFile,
            room: "http-lattice",
            latticeAnchor: .udc("006"),
            addedBy: "http-tests",
            embeddingModelID: "test-model"
        ), now: fixtureCaptureInstant)

        let (port, stop) = try startServing(fixture.dispatcher)
        defer { stop() }

        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/lattice"))
        #expect(result.status == 200)

        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        let addresses = try #require(json["addresses"] as? [[String: Any]])
        #expect(addresses.count == 1)
        #expect(addresses.first?["code"] as? String == "006")
        #expect(addresses.first?["count"] as? Int == 1)
    }

    /// GET /api/graph with absent Host must succeed (curl omits Host).
    @Test func httpGetWithAbsentHostSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let raw = "GET /api/graph HTTP/1.1\r\nContent-Length: 0\r\n\r\n"
        let resp = try #require(rawSocketRequest(port: port, rawRequest: raw))
        let text = String(data: resp, encoding: .utf8) ?? ""
        #expect(text.hasPrefix("HTTP/1.1 200"),
                "GET /api/graph with absent Host must return 200; got: \(text.prefix(40))")
    }

    @Test func isLoopbackHostMatchesSharedR86Fixture() throws {
        let fixtureURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/loopback_host_vectors.json")
            .standardizedFileURL
        let root = try #require(
            try JSONSerialization.jsonObject(with: Data(contentsOf: fixtureURL)) as? [String: Any])
        let cases = try #require(root["cases"] as? [[String: Any]])

        // A missing or truncated fixture must not pass by checking nothing.
        #expect(cases.count >= 50, "shared Host-grammar fixture must carry at least 50 cases; got \(cases.count)")

        for (index, testCase) in cases.enumerated() {
            let hostField = try #require(testCase["host"], "case \(index) has no host key")
            let host: String?
            if hostField is NSNull {
                host = nil  // JSON null is an absent Host header
            } else {
                host = try #require(hostField as? String,
                                    "case \(index) host is neither null nor a string")
            }
            let expected = try #require(testCase["loopback"] as? Bool,
                                        "case \(index) has no boolean loopback")
            let actual = isLoopbackHost(host)
            #expect(actual == expected,
                    "isLoopbackHost(\(Self.escapedForMessage(host))) returned \(actual); shared Host-grammar fixture expects \(expected)")
        }
    }

    /// Render a Host value for a failure message: quoted, with every character
    /// outside printable ASCII written as a `\u{...}` escape. A trailing NBSP,
    /// CR, LF or NUL in a fixture case then shows up in the report instead of
    /// being invisible. `nil` is the absent Host header.
    private static func escapedForMessage(_ host: String?) -> String {
        guard let host else { return "nil (absent Host)" }
        let body = host.unicodeScalars.map { scalar -> String in
            if (0x20...0x7E).contains(scalar.value) { return String(Character(scalar)) }
            return "\\u{\(String(scalar.value, radix: 16, uppercase: true))}"
        }.joined()
        return "\"\(body)\""
    }
}

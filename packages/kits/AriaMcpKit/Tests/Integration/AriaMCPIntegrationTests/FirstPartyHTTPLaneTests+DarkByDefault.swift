// FirstPartyHTTPLaneTests: with no first-party server the lane is unavailable and
// never advertised.

import Testing
import Foundation
@testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Dark by default

    @Test("With no first-party server the entire subtree is unavailable")
    func subtreeUnavailableWhenDark() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher, firstPartyAuth: nil)
        defer { stop() }

        // A well-formed JSON-RPC body that WOULD dispatch on the public lane.
        // It must not be parsed or dispatched here — 404, not 200.
        for target in [
            "/mcp/first-party",
            "/mcp/first-party/session/challenge",
            "/mcp/first-party/session/establish",
        ] {
            let response = send(port: port, raw: rawRequest(
                target: target,
                headers: [("Content-Type", "application/json")],
                body: #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
            ))
            #expect(statusLine(response).contains("404"), "\(target) must be unavailable while dark")
            #expect(response?.contains("\"result\"") != true, "\(target) must never dispatch while dark")
        }
    }

    @Test("A dark daemon never advertises the first-party capability")
    func darkDaemonDoesNotAdvertise() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher, firstPartyAuth: nil)
        defer { stop() }
        let response = send(port: port, raw: rawRequest(
            target: "/",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#
        ))
        #expect(statusLine(response).contains("200"))
        #expect(response?.contains("authenticated-first-party") == false)
        #expect(response?.contains("instanceIdentifier") == false)
    }
}

// FirstPartyHTTPLaneTests: the handshake and authenticated requests on the wire, and the
// third-party lane left unchanged while the first-party lane is armed.

import Testing
import Foundation
import ServingLib
@_spi(FirstPartyTestRoot) @testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Armed lane: authentication on the wire

    @Test("A full handshake and an authenticated request succeed with a verifiable response MAC")
    func authenticatedRoundTrip() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(
            dispatcher, firstPartyAuth: auth
        )
        defer { stop() }

        // Handshake in-process; the wire form of the handshake is exercised by
        // the challenge route below.
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let body = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let mac = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, method: "POST", path: "/mcp/first-party",
            contentType: "application/json", body: Data(body.utf8),
            profile: .mootx01
        )
        let response = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [
                ("Content-Type", "application/json"),
                ("Authorization", "Mootx01Session "
                    + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
                ("Mootx01-Sequence", "1"),
                ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(mac)),
            ],
            body: body
        ))
        #expect(statusLine(response).contains("200"))
        #expect(response?.contains("Mootx01-Response-MAC") == true)

        // The client's half: recompute the response MAC over the exact body.
        let parts = try #require(response?.components(separatedBy: "\r\n\r\n"))
        let responseBody = parts.count > 1 ? parts[1] : ""
        let expected = FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, status: 200, contentType: "application/json",
            body: Data(responseBody.utf8),
            profile: .mootx01
        )
        #expect(response?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true,
                "the response MAC must verify over the exact transmitted body")
    }

    @Test("An unauthenticated request is refused without parsing or dispatching")
    func unauthenticatedRefused() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(
            dispatcher, firstPartyAuth: auth
        )
        defer { stop() }

        // A syntactically perfect JSON-RPC call with no credentials at all.
        let response = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        ))
        #expect(statusLine(response).contains("401"))
        // The parse-before-MAC sentinel: a dispatched ping would have produced a
        // result object. Its absence is the evidence that middleware ran first.
        #expect(response?.contains("\"result\"") != true)
        #expect(response?.contains("Mootx01-Response-MAC") != true)
    }

    @Test("A duplicated authentication header on the wire is refused")
    func duplicateHeaderOnTheWireRefused() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(
            dispatcher, firstPartyAuth: auth
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let body = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let mac = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, method: "POST", path: "/mcp/first-party",
            contentType: "application/json", body: Data(body.utf8),
            profile: .mootx01
        )
        // Two Mootx01-Sequence lines. LoopbackHTTP would have collapsed these to
        // "2" before anything could object; the strict parser keeps both.
        let response = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [
                ("Content-Type", "application/json"),
                ("Authorization", "Mootx01Session "
                    + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
                ("Mootx01-Sequence", "1"),
                ("Mootx01-Sequence", "2"),
                ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(mac)),
            ],
            body: body
        ))
        #expect(statusLine(response).contains("401"))
        #expect(response?.contains("\"result\"") != true)
    }

    @Test("A notification receives a MACed empty 204")
    func notificationReceivesMACed204() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(
            dispatcher, firstPartyAuth: auth
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let body = #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        let mac = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, method: "POST", path: "/mcp/first-party",
            contentType: "application/json", body: Data(body.utf8),
            profile: .mootx01
        )
        let response = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [
                ("Content-Type", "application/json"),
                ("Authorization", "Mootx01Session "
                    + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
                ("Mootx01-Sequence", "1"),
                ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(mac)),
            ],
            body: body
        ))
        // 204, not the third-party lane's bare 202 — and authenticated.
        #expect(statusLine(response).contains("204"))
        let expected = FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, status: 204, contentType: "", body: Data(),
            profile: .mootx01
        )
        #expect(response?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true)
    }

    @Test("The challenge route rejects a wrong descriptor digest over the wire")
    func challengeRouteRejectsWrongDigest() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(
            dispatcher, firstPartyAuth: auth
        )
        defer { stop() }

        let payload = #"{"clientNonce":"\#(FirstPartyAuthProtocol.base64URLEncode([UInt8](repeating: 0xC1, count: 32)))","descriptorDigest":"\#(FirstPartyAuthProtocol.base64URLEncode([UInt8](repeating: 0xEE, count: 32)))"}"#
        let response = send(port: port, raw: rawRequest(
            target: "/mcp/first-party/session/challenge",
            headers: [("Content-Type", "application/json")],
            body: payload
        ))
        #expect(statusLine(response).contains("401"))
        #expect(await auth.liveChallengeCount == 0)
    }

    @Test("The third-party lane is unchanged while the first-party lane is armed")
    func thirdPartyLaneUnaffected() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher, firstPartyAuth: auth)
        defer { stop() }

        // The public lane answers unauthenticated and keeps its bare 202 for notifications.
        let call = send(port: port, raw: rawRequest(
            target: "/",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        ))
        #expect(statusLine(call).contains("200"))
        #expect(call?.contains("\"result\"") == true)

        let notification = send(port: port, raw: rawRequest(
            target: "/",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        ))
        #expect(statusLine(notification).contains("202"))

        // This dispatcher was never given an identity, so it must not advertise.
        let initialize = send(port: port, raw: rawRequest(
            target: "/",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#
        ))
        #expect(initialize?.contains("authenticated-first-party") == false)
    }
}

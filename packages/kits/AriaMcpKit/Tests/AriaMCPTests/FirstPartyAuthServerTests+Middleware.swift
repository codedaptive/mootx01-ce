// FirstPartyAuthServerTests+Middleware.swift: request authentication: MAC coverage, duplicate headers, and replay refusal.
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension FirstPartyAuthServerTests {

    // MARK: Middleware

    @Test("A well-formed signed request authenticates")
    func happyPath() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)
        let request = firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 1
        )
        let authenticated = try await server.authenticate(request)
        #expect(authenticated.sequence == 1)
        #expect(authenticated.sessionIdentifier == session.sessionIdentifier)
    }

    @Test("A duplicated authentication header is refused rather than resolved last-wins")
    func duplicateHeaderRefused() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)
        // A second Mootx01-Sequence line. LoopbackHTTP would have collapsed this
        // to one value before the lane ever saw it; the strict parser keeps both
        // so it can be refused.
        let request = firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 1,
            extraHeaders: [StrictHeaderField(name: "mootx01-sequence", value: "2")]
        )
        await #expect(throws: FirstPartyAuthError.malformedCredentials) {
            try await server.authenticate(request)
        }
    }

    @Test("Mutating any MAC-covered field is refused", arguments: [
        "method", "target", "contentType", "body", "sequence", "session",
    ])
    func mutatedFieldsRefused(field: String) async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)

        // Sign one request, then alter one covered field after signing.
        var request = firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 1
        )
        var headers = request.headers
        switch field {
        case "method":
            request = StrictHTTPRequest(
                method: "PUT", requestTarget: request.requestTarget,
                headers: headers, body: request.body
            )
        case "target":
            request = StrictHTTPRequest(
                method: request.method, requestTarget: "/mcp/first-party?x=1",
                headers: headers, body: request.body
            )
        case "contentType":
            headers = headers.map {
                $0.name == "content-type"
                    ? StrictHeaderField(name: "content-type", value: "text/plain") : $0
            }
            request = StrictHTTPRequest(
                method: request.method, requestTarget: request.requestTarget,
                headers: headers, body: request.body
            )
        case "body":
            request = StrictHTTPRequest(
                method: request.method, requestTarget: request.requestTarget,
                headers: headers, body: Data(#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#.utf8)
            )
        case "sequence":
            headers = headers.map {
                $0.name == "mootx01-sequence"
                    ? StrictHeaderField(name: "mootx01-sequence", value: "7") : $0
            }
            request = StrictHTTPRequest(
                method: request.method, requestTarget: request.requestTarget,
                headers: headers, body: request.body
            )
        default:
            headers = headers.map {
                $0.name == "authorization"
                    ? StrictHeaderField(
                        name: "authorization",
                        value: "\(ServingProfile.mootx01.authorizationScheme) "
                            + FirstPartyAuthProtocol.base64URLEncode([UInt8](repeating: 0x09, count: 16))
                      )
                    : $0
            }
            request = StrictHTTPRequest(
                method: request.method, requestTarget: request.requestTarget,
                headers: headers, body: request.body
            )
        }

        await #expect(throws: (any Error).self) { try await server.authenticate(request) }
    }

    @Test("A failed MAC does not burn the sequence")
    func failedMACDoesNotCommitReplayState() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)

        // Forge sequence 1 with a body that was never signed.
        let forged = StrictHTTPRequest(
            method: "POST", requestTarget: "/mcp/first-party",
            headers: firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 1
            ).headers,
            body: Data(#"{"jsonrpc":"2.0","id":666,"method":"ping"}"#.utf8)
        )
        await #expect(throws: FirstPartyAuthError.badRequestMAC) {
            try await server.authenticate(forged)
        }
        // The legitimate client's sequence 1 must still be usable. If replay
        // state were committed before the MAC verified, an unauthenticated peer
        // could lock a client out by burning its sequence numbers.
        let genuine = firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 1
        )
        let ok = try await server.authenticate(genuine)
        #expect(ok.sequence == 1)
    }

    @Test("Replays are refused and out-of-order arrivals are accepted")
    func replayAndConcurrency() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)

        func send(_ sequence: UInt64) async throws -> UInt64 {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: sequence
            )).sequence
        }

        #expect(try await send(1) == 1)
        #expect(try await send(3) == 3)   // arrives before 2
        #expect(try await send(2) == 2)   // genuine concurrency, not replay
        await #expect(throws: FirstPartyAuthError.replayedSequence) { _ = try await send(2) }
        await #expect(throws: FirstPartyAuthError.replayedSequence) { _ = try await send(1) }
        // Zero is never legal.
        await #expect(throws: FirstPartyAuthError.malformedCredentials) { _ = try await send(0) }
    }

    @Test("A sequence older than the window is refused")
    func tooOldSequenceRefused() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)
        _ = try await server.authenticate(firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 500
        ))
        await #expect(throws: FirstPartyAuthError.replayedSequence) {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 500 - 128
            ))
        }
    }
}

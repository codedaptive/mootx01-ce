// FirstPartyLaneSeparationTests: the first-party identity never reaches the public lane.

import Testing
import Foundation
import ServingLib
@testable import AriaMCP

extension FirstPartyLaneSeparationTests {

    // MARK: Identity must not cross lanes

    @Test("With the lane armed, the PUBLIC initialize still advertises nothing")
    func publicInitializeNeverAdvertisesWhileArmed() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let auth = makeAuth(descriptor)
        let (port, stop) = try serve(try await makeDispatcher(), auth: auth)
        defer { stop() }

        let response = send(port: port, raw:
            "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
            + "Content-Length: 88\r\n\r\n"
            + #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#
        )
        #expect(response?.contains("200") == true)
        // The identity is the daemon's private routing state. None of it may
        // appear to an unauthenticated caller.
        #expect(response?.contains("authenticated-first-party") == false)
        #expect(response?.contains("instanceIdentifier") == false)
        #expect(response?.contains("estateIdentifier") == false)
        #expect(response?.contains("descriptorGeneration") == false)
        #expect(response?.contains("credentialGeneration") == false)
        #expect(response?.contains(descriptor.instanceIdentifier.uuidString) == false)
        #expect(response?.contains(descriptor.estateIdentifier.uuidString) == false)
    }

    @Test("An identity-bearing dispatcher cannot make the public lane advertise")
    func publicLaneStripsAnInjectedIdentity() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let auth = makeAuth(descriptor)
        // Deliberately hand in a dispatcher already carrying an identity.
        // The public lane must strip it anyway.
        let poisoned = try await makeDispatcher().withFirstPartyIdentity(auth.identity)
        let (port, stop) = try serve(poisoned, auth: auth)
        defer { stop() }

        let response = send(port: port, raw:
            "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
            + "Content-Length: 88\r\n\r\n"
            + #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#
        )
        #expect(response?.contains("authenticated-first-party") == false)
        #expect(response?.contains(descriptor.instanceIdentifier.uuidString) == false)
    }

    @Test("The FIRST-PARTY initialize reports the identity even from a dark dispatcher")
    func firstPartyInitializeAlwaysCarriesIdentity() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let auth = makeAuth(descriptor)
        // A plain, dark dispatcher — exactly what production passes. The lane
        // must still answer truthfully, because it takes the identity from the
        // authenticator rather than from the caller.
        let (port, stop) = try serve(try await makeDispatcher(), auth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let body = #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#
        let mac = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, method: "POST", path: "/mcp/first-party",
            contentType: "application/json", body: Data(body.utf8),
            profile: .mootx01
        )
        let response = send(port: port, raw:
            "POST /mcp/first-party HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
            + "Authorization: Mootx01Session "
            + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier) + "\r\n"
            + "Mootx01-Sequence: 1\r\n"
            + "Mootx01-Request-MAC: " + FirstPartyAuthProtocol.base64URLEncode(mac) + "\r\n"
            + "Content-Length: \(body.utf8.count)\r\n\r\n" + body
        )
        #expect(response?.contains("authenticated-first-party") == true)
        #expect(response?.contains(descriptor.instanceIdentifier.uuidString) == true)
        #expect(response?.contains(descriptor.estateIdentifier.uuidString) == true)
    }
}

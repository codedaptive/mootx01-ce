// FirstPartyHTTPLaneTests: hosted-estates refusals and request shapes (no session,
// restricted session, params, notifications, null id).

import Testing
import Foundation
import GeniusLocusKit
import ServingLib
@testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Hosted estates on the authenticated lane: refusals and request shapes

    @Test("hosted-estates is refused unauthenticated and absent from the plain lane, while the authenticated call lists")
    func hostedEstatesRefusedUnauthenticatedAndAbsentFromPlainLane() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-unauthenticated")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }

        // Positive control: the same body on a verified session does list the
        // estate, so the refusals below are about authentication, not about a
        // method that was never there.
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let authenticated = authenticatedRequest(port: port, session: session, sequence: 1, body: hostedEstatesBody(id: 1))
        let listing = try hostedListing(authenticated)
        #expect(listing.hosted.map(\.estateUUID) == [handle.estateUUID.uuidString])

        // No session and no MAC: refused before the body is parsed.
        let unauthenticated = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [("Content-Type", "application/json")],
            body: hostedEstatesBody(id: 2)
        ))
        #expect(statusLine(unauthenticated).contains("401"))
        #expect(unauthenticated?.contains("\"hosted\"") != true)
        let refusal = try responseObject(unauthenticated)
        #expect(Set(refusal.keys) == ["error"])
        #expect(refusal["error"] as? String == "unauthorized")

        // The plain unauthenticated lane: the same method is not a method there.
        let plain = send(port: port, raw: rawRequest(
            target: "/mcp",
            headers: [("Content-Type", "application/json")],
            body: hostedEstatesBody(id: 3)
        ))
        #expect(plain?.contains("\"hosted\"") != true)
        let plainError = try errorObject(plain)
        #expect(plainError["code"] as? Int == JSONRPCErrorCode.methodNotFound)
    }

    @Test("a restricted session is answered method-not-found, and an owner session on the same server is still listed")
    func hostedEstatesRestrictedSessionIsMethodNotFound() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-restricted")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }

        let restrictedSession = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let restrict = authenticatedRequest(port: port, session: restrictedSession, sequence: 1, body:
            #"{"jsonrpc":"2.0","id":1,"method":"mootx01/session/restrict-recall-to-exportable"}"#)
        #expect(restrict?.contains("\"restricted\":true") == true)
        let refused = authenticatedRequest(port: port, session: restrictedSession, sequence: 2, body: hostedEstatesBody(id: 2))
        expectSealed(refused, session: restrictedSession, sequence: 2)
        let error = try errorObject(refused)
        #expect(error["code"] as? Int == JSONRPCErrorCode.methodNotFound)
        #expect(refused?.contains("\"hosted\"") != true)

        // The restriction binds its own session only; the owner's listing is intact.
        let ownerSession = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let owner = authenticatedRequest(port: port, session: ownerSession, sequence: 1, body: hostedEstatesBody(id: 3))
        let listing = try hostedListing(owner)
        #expect(listing.hosted.map(\.estateUUID) == [handle.estateUUID.uuidString])
    }

    @Test("restricted hosted-estates notifications receive a sealed empty 204")
    func hostedEstatesNotificationFromRestrictedSessionReceivesSealed204() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-restricted-no-id")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let restrict = authenticatedRequest(port: port, session: session, sequence: 1, body:
            #"{"jsonrpc":"2.0","id":1,"method":"mootx01/session/restrict-recall-to-exportable"}"#)
        #expect(restrict?.contains("\"restricted\":true") == true)

        let response = authenticatedRequest(port: port, session: session, sequence: 2, body:
            #"{"jsonrpc":"2.0","method":"mootx01/host/hosted-estates"}"#)
        #expect(statusLine(response).contains("204"))
        #expect(response?.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") == "")
        let expected = FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 2, status: 204, contentType: "", body: Data(),
            profile: .mootx01
        )
        #expect(response?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true)
        #expect(response?.contains("\"hosted\"") != true)
        #expect(response?.contains("\"error\"") != true)
    }

    @Test("hosted-estates with params, on an unrestricted session, is a sealed invalid-params error, never a listing")
    func hostedEstatesWithParamsIsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-params")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body:
            #"{"jsonrpc":"2.0","id":1,"method":"mootx01/host/hosted-estates","params":{}}"#)
        expectSealed(response, session: session, sequence: 1)
        let error = try errorObject(response)
        #expect(error["code"] as? Int == JSONRPCErrorCode.invalidParams)
        #expect(error["message"] as? String == "Invalid hosted estates request")
        #expect(response?.contains("\"hosted\"") != true)
    }

    @Test("hosted-estates notifications receive a sealed empty 204, with or without params")
    func hostedEstatesNotificationReceivesSealed204() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-no-id")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let bodies = [
            #"{"jsonrpc":"2.0","method":"mootx01/host/hosted-estates"}"#,
            #"{"jsonrpc":"2.0","method":"mootx01/host/hosted-estates","params":{}}"#,
        ]
        for (index, body) in bodies.enumerated() {
            let sequence = UInt64(index + 1)
            let response = authenticatedRequest(port: port, session: session, sequence: sequence, body: body)
            #expect(statusLine(response).contains("204"))
            #expect(response?.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") == "")
            let expected = FirstPartyAuthProtocol.responseMAC(
                sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
                sequence: sequence, status: 204, contentType: "", body: Data(),
                profile: .mootx01
            )
            #expect(response?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true)
        }
    }

    @Test("hosted-estates on an unrestricted session with a null id and no params returns a sealed listing")
    func hostedEstatesWithNullIdReturnsListing() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-null-id")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body:
            #"{"jsonrpc":"2.0","id":null,"method":"mootx01/host/hosted-estates"}"#)
        expectSealed(response, session: session, sequence: 1)
        let object = try responseObject(response)
        #expect(object["id"] is NSNull)
        #expect(object["error"] == nil)
        let listing = try hostedListing(response)
        #expect(listing.hosted.map(\.estateUUID) == [handle.estateUUID.uuidString])
    }

    @Test("hosted-estates on an unrestricted session with a null id and params returns a sealed invalid-params error")
    func hostedEstatesWithNullIdAndParamsIsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostedEstate(on: kit, owner: "aria-mcp-hosted-null-id-params")
        let (auth, descriptor) = hostedAuth()
        let (port, stop) = try startServingFirstPartyHosted(
            hostedToolingDispatcher(kit: kit, handle: handle), auth: auth,
            estateHosts: [EstateHostStatus(handle: handle, dutyState: { .running })],
            estateKit: kit
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let response = authenticatedRequest(port: port, session: session, sequence: 1, body:
            #"{"jsonrpc":"2.0","id":null,"method":"mootx01/host/hosted-estates","params":{}}"#)
        expectSealed(response, session: session, sequence: 1)
        let error = try errorObject(response)
        #expect(error["code"] as? Int == -32602)
        #expect(error["message"] as? String == "Invalid hosted estates request")
        #expect(response?.contains("\"hosted\"") != true)
    }
}

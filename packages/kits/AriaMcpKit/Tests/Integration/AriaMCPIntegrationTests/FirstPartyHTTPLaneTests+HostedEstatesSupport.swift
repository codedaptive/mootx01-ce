// FirstPartyHTTPLaneTests helpers for the hosted-estates tests: the listing shape,
// estates, dispatchers, an armed rostered server and the sealed-reply checks.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Hosted estates on the authenticated lane (mootx01/host/hosted-estates)
    //
    // The authenticated lane answers the same listing as GET /api/admin/estates
    // (ARIA_MCP_INTERFACE section 13.1). The method is answered in HTTPServer after
    // the MAC check and the parse, so a peer without a verified session gets the
    // 401 and never a listing. A restricted (exportable-only) session is refused
    // as method-not-found: the hosted-estates view is a whole-serve surface.

    /// One hosted-estates entry as the wire writes it. `Decodable` ignores extra
    /// keys, so the exact key set is checked separately against the shape fixture.
    struct HostedEstateRow: Decodable, Equatable {
        let estateUUID: String
        let estateName: String
        let kind: String
        let backend: String
        let mountState: String
        let dutyState: String
    }

    /// The `{"hosted": [...]}` body. The admin listing and the first-party
    /// `result` are both held to this one shape.
    struct HostedEstatesListing: Decodable, Equatable {
        let hosted: [HostedEstateRow]
    }

    /// The hosted-estates request with the given JSON-RPC id and no params.
    func hostedEstatesBody(id: Int) -> String {
        #"{"jsonrpc":"2.0","id":\#(id),"method":"mootx01/host/hosted-estates"}"#
    }

    /// A first-party auth server over the fixed root, built by the suite's own
    /// fixture, and the descriptor it signs for.
    func hostedAuth() -> (auth: FirstPartyAuthServer, descriptor: FirstPartyDescriptor) {
        let descriptor = ServerFixtures.signedDescriptor()
        let (auth, _) = ServerFixtures.makeServer(descriptor: descriptor)
        return (auth, descriptor)
    }

    /// Open one in-memory estate on `kit`. It is neither registered with a
    /// dispatcher nor rostered; each test decides which of those it becomes.
    func openHostedEstate(on kit: GeniusLocusKit, owner: String) async throws -> EstateHandle {
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.fixtureCaptureInstant)
        return try await kit.open(
            storage: storage, owner: credentials, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant
        )
    }

    /// A dispatcher with tooling, whose default estate is `handle`.
    func hostedToolingDispatcher(kit: GeniusLocusKit, handle: EstateHandle) -> ARIA_MCPDispatcher {
        ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "1.1.0"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
    }

    /// Serve one `HTTPServer` with the first-party lane armed. The roster and the
    /// kit come from this instance: it is entered through `serve(withFD:)`, so
    /// `estateHosts` and `estateKit` reach the hosted-estates handler the same way
    /// they reach GET /api/admin/estates. Calling `stop` cancels the task, which
    /// closes the listener.
    func startServingFirstPartyHosted(
        _ dispatcher: ARIA_MCPDispatcher,
        auth: FirstPartyAuthServer,
        estateHosts: [EstateHostStatus] = [],
        estateKit: GeniusLocusKit? = nil
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(
            dispatcher: dispatcher, port: 0, firstPartyAuth: auth,
            estateHosts: estateHosts, estateKit: estateKit
        )
        let (listenFD, port) = try server.bind()
        let task = Task { await server.serve(withFD: listenFD) }
        return (port, { task.cancel() })
    }

    /// GET /api/admin/estates on the unauthenticated lane of the same server.
    func adminEstatesReply(port: UInt16) -> String? {
        send(port: port, raw: "GET /api/admin/estates HTTP/1.1\r\nHost: 127.0.0.1\r\n"
            + "Content-Type: application/json\r\nContent-Length: 0\r\n\r\n")
    }

    /// The `result` object of a JSON-RPC reply.
    func resultObject(_ response: String?) throws -> [String: Any] {
        try #require(try responseObject(response)["result"] as? [String: Any])
    }

    /// The `error` object of a JSON-RPC reply.
    func errorObject(_ response: String?) throws -> [String: Any] {
        try #require(try responseObject(response)["error"] as? [String: Any])
    }

    /// A hosted-estates reply's `result`, decoded into the shape the admin body uses.
    func hostedListing(_ response: String?) throws -> HostedEstatesListing {
        let data = try JSONSerialization.data(withJSONObject: try resultObject(response))
        return try JSONDecoder().decode(HostedEstatesListing.self, from: data)
    }

    /// The reply is HTTP 200 and carries a response MAC that verifies over the
    /// exact transmitted body, bound to the request's sequence number.
    func expectSealed(
        _ response: String?,
        session: (sessionIdentifier: [UInt8], sessionKey: [UInt8]),
        sequence: UInt64
    ) {
        #expect(statusLine(response).contains("200"))
        let body = response?.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") ?? ""
        let expected = FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: sequence, status: 200, contentType: "application/json", body: Data(body.utf8),
            profile: .mootx01
        )
        #expect(response?.contains(FirstPartyAuthProtocol.base64URLEncode(expected)) == true,
                "the response MAC must verify over the exact transmitted body")
    }

    /// The fixture's entry keys: the exact key set every admin listing entry carries.
    func hostedEntryKeys() throws -> Set<String> {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_admin_estates_shape.json")
            .standardizedFileURL
        let data = try Data(contentsOf: url)
        let shape = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        return Set(try #require(shape["entryKeys"] as? [String]))
    }
}

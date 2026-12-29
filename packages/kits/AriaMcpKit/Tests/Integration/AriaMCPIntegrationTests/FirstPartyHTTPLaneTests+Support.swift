// FirstPartyHTTPLaneTests support: the test doubles (Community handlers, estate executor
// contexts, a stable provider, a fixed recall-policy authority) and the harness (dispatchers,
// a loopback server with the lane armed or dark, raw and MACed requests, response readers)
// that the suite's test files share. It is over 150 lines because it is this suite's
// shared setup file: its doubles sit beside its harness.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import LoopbackHTTP
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
import SubstrateKernel
#endif

extension FirstPartyHTTPLaneTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-first-party-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant
        )
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "1.1.0")
        return ARIA_MCPDispatcher(info: info, tooling: ToolDispatcher(kit: kit, handle: handle))
    }

    func makeProviderDispatcher(
        _ provider: any FirstPartyProvider,
        communityHandler: any CommunityToolHandler = NoopCommunityHandler(),
        recallPolicyAuthority: any FirstPartyRecallPolicyAuthority = FirstPartyNoGrantRecallPolicyAuthority()
    ) -> ARIA_MCPDispatcher {
        ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "1.1.0"),
            communityHandler: communityHandler,
            firstPartyProvider: provider,
            firstPartyRecallPolicyAuthority: recallPolicyAuthority)
    }

    /// Serve on an OS-assigned port, optionally with the first-party lane armed.
    func startServing(
        _ dispatcher: ARIA_MCPDispatcher,
        firstPartyAuth: FirstPartyAuthServer?
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: firstPartyAuth)
        let (listenFD, port) = try server.bind()
        let auth = firstPartyAuth
        let thread = Thread {
            while let cfd = POSIXSocket.acceptOne(listenFD) {
                Task {
                    await HTTPServer.serve(
                        cfd, dispatcher: dispatcher, maxBodyBytes: 4 * 1024 * 1024,
                        sseGate: globalSSEConcurrencyGate, firstPartyAuth: auth
                    )
                }
            }
        }
        thread.name = "aria-mcp.http.first-party.test.accept"
        thread.start()
        return (port, { close(listenFD) })
    }

    /// Compose a raw HTTP/1.1 request.
    func rawRequest(target: String, headers: [(String, String)], body: String) -> String {
        var text = "POST \(target) HTTP/1.1\r\nHost: 127.0.0.1\r\n"
        for (name, value) in headers { text += "\(name): \(value)\r\n" }
        text += "Content-Length: \(body.utf8.count)\r\n\r\n\(body)"
        return text
    }

    func statusLine(_ response: String?) -> String {
        response?.components(separatedBy: "\r\n").first ?? ""
    }

    func stableProviderCompatibilityJSON(
        digest: String = FirstPartyProviderCatalog.capabilityDigest
    ) -> String {
        #"{"contract_version":"\#(FirstPartyProviderCatalog.contractVersion)","aria_supported_version":"\#(FirstPartyProviderCatalog.supportedARIAVersion)","capability_digest":"\#(digest)"}"#
    }

    func legacyStableProviderCompatibilityJSON() -> String {
        #"{"contract_version":"\#(FirstPartyProviderCatalog.legacyContractVersion)","aria_supported_version":"\#(FirstPartyProviderCatalog.supportedARIAVersion)","capability_digest":"\#(FirstPartyProviderCatalog.legacyCapabilityDigest)"}"#
    }

    /// The FirstPartyProvider 1.1.0 tuple. The server admits it and refuses
    /// the list's exportable selector on it, before dispatch.
    func priorStableProviderCompatibilityJSON() -> String {
        #"{"contract_version":"1.1.0","aria_supported_version":"\#(FirstPartyProviderCatalog.supportedARIAVersion)","capability_digest":"3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e"}"#
    }

    func signedDescriptor(for estateID: UUID) -> FirstPartyDescriptor {
        var descriptor = ServerFixtures.signedDescriptor()
        descriptor.estateIdentifier = estateID
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: Vectors.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01))
        return descriptor
    }

    func responseObject(_ response: String?) throws -> [String: Any] {
        let body = try #require(response?.components(separatedBy: "\r\n\r\n").last)
        return try #require(JSONSerialization.jsonObject(with: Data(body.utf8)) as? [String: Any])
    }

    func sqliteBytes(_ url: URL) throws -> [Data] {
        try [url, URL(fileURLWithPath: url.path + "-wal"), URL(fileURLWithPath: url.path + "-shm")].map {
            FileManager.default.fileExists(atPath: $0.path) ? try Data(contentsOf: $0) : Data()
        }
    }

    func authenticatedRequest(
        port: UInt16, session: (sessionIdentifier: [UInt8], sessionKey: [UInt8]),
        sequence: UInt64, body: String
    ) -> String? {
        let mac = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier, sequence: sequence,
            method: "POST", path: "/mcp/first-party", contentType: "application/json", body: Data(body.utf8), profile: .mootx01)
        return send(port: port, raw: rawRequest(target: "/mcp/first-party", headers: [
            ("Content-Type", "application/json"),
            ("Authorization", "Mootx01Session " + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
            ("Mootx01-Sequence", String(sequence)),
            ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(mac)),
        ], body: body))
    }

    struct NoopCommunityHandler: CommunityToolHandler {
        func isCommunityTool(_ name: String) -> Bool { false }
        var communityToolList: [ProjectedTool] { [] }
        func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
            throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "Method not found: \(name)")
        }
    }

    final class CommunityInvocationLog: @unchecked Sendable {
        var dispatches = 0
    }

    /// A nonempty fixture for the authenticated aggregate test. Keep
    /// NoopCommunityHandler in the stable-provider tests: those fixtures prove
    /// that an installed empty Community composition cannot leak a tool.
    struct OneCommunityHandler: CommunityToolHandler {
        let log: CommunityInvocationLog

        func isCommunityTool(_ name: String) -> Bool {
            name == "moot_community_http_test"
        }

        var communityToolList: [ProjectedTool] {
            [ProjectedTool(
                name: "moot_community_http_test",
                description: "Exercise the authenticated Community route.",
                inputSchema: .object(["type": .string("object")]),
                provenance: .community)]
        }

        func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
            log.dispatches += 1
            return .object(["source": .string("community-http")])
        }
    }

    actor FixedEstateExecutorContext: FirstPartyProviderExecutorContext {
        let kit: GeniusLocusKit
        let handle: EstateHandle

        init(kit: GeniusLocusKit, handle: EstateHandle) {
            self.kit = kit
            self.handle = handle
        }

        func currentEstateSession() async throws -> FirstPartyProviderEstateSession {
            FirstPartyProviderEstateSession(kit: kit, handle: handle)
        }
    }

    actor RotatingEstateExecutorContext: FirstPartyProviderExecutorContext {
        private let kit: GeniusLocusKit
        private let owner: OwnerCredentials
        private let estateID: UUID
        private let url: URL
        private let identityKeyStore: InMemoryEstateIdentityKeyStore
        private var handle: EstateHandle

        init(kit: GeniusLocusKit, owner: OwnerCredentials, handle: EstateHandle, url: URL,
             identityKeyStore: InMemoryEstateIdentityKeyStore) {
            self.kit = kit
            self.owner = owner
            self.estateID = handle.estateUUID
            self.url = url
            self.identityKeyStore = identityKeyStore
            self.handle = handle
        }

        func currentEstateSession() async throws -> FirstPartyProviderEstateSession {
            FirstPartyProviderEstateSession(kit: kit, handle: handle)
        }

        func closeActive() async throws { try await kit.close(handle) }

        func reopen() async throws {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)))
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: FirstPartyHTTPLaneTests.fixtureCaptureInstant)
            handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: identityKeyStore, now: FirstPartyHTTPLaneTests.fixtureCaptureInstant)
        }
    }

    actor FirstPartyHTTPProvider: FirstPartyProvider {
        private(set) var contexts: [FirstPartyProviderCallContext] = []

        func isFirstPartyProviderTool(_ name: String) async -> Bool {
            name == "stable.first_party.http"
        }

        var firstPartyProviderToolList: [ProjectedTool] {
            get async {
                [ProjectedTool(
                    name: "stable.first_party.http",
                    description: "Exercise a verified stable provider route.",
                    inputSchema: .object(["type": .string("object")]),
                    provenance: .product)]
            }
        }

        func dispatchFirstPartyProviderTool(
            name: String, arguments: JSONValue, context: FirstPartyProviderCallContext
        ) async throws -> JSONValue {
            contexts.append(context)
            return .object(["source": .string("stable-first-party-http")])
        }

        func callCount() -> Int { contexts.count }
    }

    struct FixedFirstPartyRecallPolicyAuthority: FirstPartyRecallPolicyAuthority {
        func currentFirstPartyRecallPolicy(
            for caller: FirstPartyProviderCallContext
        ) async -> FirstPartyRecallPolicy {
            FirstPartyRecallPolicy(maximumSensitivity: .restricted, exportability: .exportableOnly)
        }
    }
}

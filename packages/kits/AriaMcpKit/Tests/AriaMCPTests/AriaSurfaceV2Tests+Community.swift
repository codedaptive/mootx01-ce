// AriaSurfaceV2Tests+Community.swift: the community-only surface, the caller's unlock and recall grant, and authenticated namespaces.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

extension AriaSurfaceV2Tests {
    @Test func communityOnlyV2SurfaceStaysEmptyAcrossDirectAuthenticatedAndPublicLanes() async throws {
        let communityLog = V2CommunityHandlerInvocationLog()
        let firstPartyHandler = V2FirstPartyHandlerSpy()
        let direct = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"),
            communityHandler: V2CommunityHandlerSpy(log: communityLog),
            firstPartyHandler: firstPartyHandler)
        let authenticated = direct.withFirstPartyIdentity(testIdentity())
        let publicLane = authenticated.publicLane

        #expect(direct.firstPartyIdentity == nil)
        #expect(authenticated.firstPartyIdentity != nil)
        #expect(publicLane.firstPartyIdentity == nil)
        #expect(publicLane.firstPartyHandler == nil)
        #expect(direct.tools.isEmpty)
        #expect(authenticated.tools.isEmpty)
        #expect(publicLane.tools.isEmpty)

        for dispatcher in [direct, authenticated, publicLane] {
            #expect(try await listedToolNames(dispatcher).isEmpty)
            try await expectInactiveTeachmeRejected(dispatcher)
            let communityResponse = try #require(await dispatcher.handle(JSONRPCRequest(
                id: .integer(1),
                method: "tools/call",
                params: .object([
                    "name": .string("moot_community_test"),
                    "arguments": .object([:]),
                ])
            )))
            guard case .error(let error) = communityResponse.payload else {
                Issue.record("an unverified Community call unexpectedly reached a handler")
                return
            }
            #expect(error.code == JSONRPCErrorCode.methodNotFound)
        }

        #expect(communityLog.toolListReads == 0)
        #expect(communityLog.routeChecks == 0)
        #expect(communityLog.dispatches == 0)
        let firstPartyCounts = await firstPartyHandler.invocationCounts()
        #expect(firstPartyCounts.toolListReads == 0)
        #expect(firstPartyCounts.routeChecks == 0)
        #expect(firstPartyCounts.dispatches == 0)
    }

    /// LOCUSKIT_SPEC § B-8c: a community tool call receives the
    /// caller's real unlock from the verified context, never from its
    /// arguments. A restricted (exportable-only LAN) session's call carries
    /// `.elevated` and exportable-only; an unrestricted one carries the
    /// no-grant policy. The community review reads and tombstones under it.
    @Test func communityDispatchReceivesTheCallersRealUnlock() async throws {
        for restricted in [true, false] {
            let log = V2CommunityHandlerInvocationLog()
            let lane = ARIA_MCPDispatcher(
                info: .init(name: "aria-v2-test", version: "test"),
                communityHandler: V2CommunityHandlerSpy(log: log)
            ).withVerifiedFirstPartyRequest(FirstPartyAuthenticatedRequest(
                sessionIdentifier: Array(repeating: 9, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
                sequence: 1, body: Data(), restrictsRecallToExportable: restricted),
                identity: testIdentity())
            _ = try #require(await lane.handle(JSONRPCRequest(
                id: .integer(1), method: "tools/call",
                params: .object(["name": .string("moot_community_test"), "arguments": .object([:])]))))
            #expect(log.policies == [restricted
                ? FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly)
                : .noGrant], "restricted=\(restricted)")
        }
    }

    /// The session's own policy merged with the daemon authority's
    /// (`restricted(by:)`): a restricted exportable-only session takes the
    /// lower sensitivity of the two, whatever the authority grants; an
    /// unrestricted owner session takes the authority's sensitivity.
    /// Exportability is exportable-only when either side requires it.
    @Test func recallPolicyMergeCapsARestrictedSessionAndLetsTheOwnerTakeTheGrant() {
        let owner = FirstPartyRecallPolicy.noGrant
        let restricted = FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly)
        for granted in [AdjectiveSensitivity.normal, .elevated, .restricted, .secret] {
            let authority = FirstPartyRecallPolicy(maximumSensitivity: granted, exportability: .any)
            #expect(owner.restricted(by: authority)
                == FirstPartyRecallPolicy(maximumSensitivity: granted, exportability: .any),
                "the owner takes the grant: \(granted)")
            let capped: AdjectiveSensitivity = granted.rawValue < AdjectiveSensitivity.elevated.rawValue
                ? granted : .elevated
            #expect(restricted.restricted(by: authority)
                == FirstPartyRecallPolicy(maximumSensitivity: capped, exportability: .exportableOnly),
                "a restricted session never rises above its cap: \(granted)")
        }
        let exportableAuthority = FirstPartyRecallPolicy(maximumSensitivity: .restricted, exportability: .exportableOnly)
        #expect(owner.restricted(by: exportableAuthority) == exportableAuthority)
    }

    /// A proof timestamp at the edge of `Int` (here `Int.min`) is refused, not
    /// trapped: the freshness arithmetic must not overflow on a request body
    /// value, which would crash the daemon from any loopback process.
    @Test func unlockProofAtTheEdgeOfIntIsRefusedNotTrapped() async throws {
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"),
            communityHandler: V2CommunityHandlerSpy(log: V2CommunityHandlerInvocationLog()))
        for ts in [Int.min, Int.max] {
            let response = await HTTPServer.route(
                HTTPRequest(method: "POST", path: "/api/control/unlock", query: "",
                            headers: ["host": "127.0.0.1", "content-type": "application/json"],
                            body: Data(#"{"tier":"secret","proof":{"ts":\#(ts)}}"#.utf8)),
                dispatcher: lane.publicLane)
            #expect(response.status == 403, "ts=\(ts)")
        }
        #expect(await lane.sensitivityUnlockLedger.liveTier(now: Date()) == nil, "nothing was granted")
    }

    /// The community-only dispatcher's default authority reads the live grant
    /// `POST /api/control/unlock` writes (the request `mootx01 unlock` sends),
    /// through the dispatcher's own ledger: the owner reviews up to the
    /// grant, a restricted session stays at its cap, and `POST
    /// /api/control/lock` drops the owner back to `.elevated`. A stale proof
    /// grants nothing. Fixture requests only; no live daemon.
    @Test func communityDispatcherReadsTheGrantTheControlEndpointWrites() async throws {
        let log = V2CommunityHandlerInvocationLog()
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"),
            communityHandler: V2CommunityHandlerSpy(log: log))
        func call(restricted: Bool) async throws {
            let verified = lane.withVerifiedFirstPartyRequest(FirstPartyAuthenticatedRequest(
                sessionIdentifier: Array(repeating: 5, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
                sequence: 1, body: Data(), restrictsRecallToExportable: restricted),
                identity: testIdentity())
            _ = try #require(await verified.handle(JSONRPCRequest(
                id: .integer(1), method: "tools/call",
                params: .object(["name": .string("moot_community_test"), "arguments": .object([:])]))))
        }
        func control(_ path: String, _ body: String) async -> HTTPResponse {
            await HTTPServer.route(
                HTTPRequest(method: "POST", path: path, query: "",
                            headers: ["host": "127.0.0.1", "content-type": "application/json"],
                            body: Data(body.utf8)),
                dispatcher: lane.publicLane)
        }
        let nowMs = Int(Date().timeIntervalSince1970 * 1000)

        let stale = await control("/api/control/unlock", #"{"tier":"secret","proof":{"ts":\#(nowMs - 60_000)}}"#)
        #expect(stale.status == 403)
        try await call(restricted: false)
        #expect(log.policies.last == .noGrant, "a stale proof grants nothing")

        let unlocked = await control("/api/control/unlock", #"{"tier":"secret","proof":{"ts":\#(nowMs)}}"#)
        #expect(unlocked.status == 200, "the community daemon accepts the unlock")
        let grants = await HTTPServer.route(
            HTTPRequest(method: "GET", path: "/api/control/grants", query: "",
                        headers: ["host": "127.0.0.1"], body: Data()),
            dispatcher: lane.publicLane)
        #expect(String(decoding: grants.body, as: UTF8.self).contains(#""tier":"secret""#))
        try await call(restricted: false)
        #expect(log.policies.last == FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any),
                "the owner reviews up to the live grant")
        try await call(restricted: true)
        #expect(log.policies.last == FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly),
                "a restricted session stays at its cap under a live secret grant")

        let locked = await control("/api/control/lock", "{}")
        #expect(locked.status == 200)
        try await call(restricted: false)
        #expect(log.policies.last == .noGrant, "lock drops the owner back to .elevated")
    }

    @Test func authenticatedNamespacesStayIndependentAndLegacyTupleStaysOnItsV2Route() async throws {
        let (tooling, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let publicDispatcher = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"),
            tooling: tooling)
        let publicNames = try await listedToolNames(publicDispatcher)
        #expect(publicNames.count == 93)
        #expect(publicNames.contains("moot_dream"))

        let communityLog = V2CommunityHandlerInvocationLog()
        let provider = V2StableProviderSpy()
        let authenticatedRequest = FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1,
            body: Data(),
            restrictsRecallToExportable: false)
        let providerLane = ARIA_MCPDispatcher(
            info: .init(name: "aria-v2-test", version: "test"),
            communityHandler: V2CommunityHandlerSpy(log: communityLog),
            firstPartyProvider: provider
        ).withVerifiedFirstPartyRequest(authenticatedRequest, identity: testIdentity())
        let providerNames = try await listedToolNames(providerLane)
        #expect(providerNames.count == 29)
        #expect(!providerNames.contains("moot_dream"))
        #expect(providerNames.contains("moot_community_test"))
        #expect(Set(providerNames) == Set(FirstPartyProviderCatalog.projectedTools.map(\.name))
            .union(["moot_community_test"]))

        let communityCall = try #require(await providerLane.handle(JSONRPCRequest(
            id: .integer(1),
            method: "tools/call",
            params: .object([
                "name": .string("moot_community_test"),
                "arguments": .object([:]),
            ])
        )))
        guard case .result(let communityResult) = communityCall.payload else {
            Issue.record("an admitted Community tool did not reach the Community handler")
            return
        }
        #expect(communityResult.objectValue?["source"] == .string("community"))
        #expect(await provider.calledTools().isEmpty)

        let legacyCall = try #require(await providerLane.handle(JSONRPCRequest(
            id: .integer(2),
            method: "tools/call",
            params: .object([
                "name": .string("moot_memory_get"),
                "first_party_provider": .object([
                    "contract_version": .string(FirstPartyProviderCatalog.legacyContractVersion),
                    "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
                    "capability_digest": .string(FirstPartyProviderCatalog.legacyCapabilityDigest),
                ]),
                "arguments": .object([
                    "memory_id": .string("11111111-2222-3333-4444-555555555555"),
                ]),
            ])
        )))
        guard case .result(let legacyResult) = legacyCall.payload else {
            Issue.record("the admitted provider 1.0 tuple did not reach the v2 provider implementation")
            return
        }
        #expect(legacyResult.objectValue?["implementation"] == .string("v2-provider"))
        #expect(await provider.calledTools() == ["moot_memory_get"])

        let publicLeak = try #require(await providerLane.handle(JSONRPCRequest(
            id: .integer(3),
            method: "tools/call",
            params: .object([
                "name": .string("moot_dream"),
                "first_party_provider": FirstPartyProviderCatalog.discovery.jsonValue,
                "arguments": .object([:]),
            ])
        )))
        guard case .error(let error) = publicLeak.payload else {
            Issue.record("a public-only selected operation leaked into the fixed provider lane")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
        #expect(await provider.calledTools() == ["moot_memory_get"])
        #expect(communityLog.toolListReads == 1)
        #expect(communityLog.routeChecks == 3)
        #expect(communityLog.dispatches == 1)
    }
}

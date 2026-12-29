// FirstPartyHTTPLaneTests: the armed lane's stable provider admits before mutation,
// keeps Community tools separate and runs the native mutation grammar.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import ServingLib
@_spi(FirstPartyTestRoot) @testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Armed lane

    @Test("authenticated stable provider admits before mutation and never leaks Community into selected v2")
    func authenticatedStableProviderCaptureAndReadback() async throws {
        let directory = ScratchDirectory.active
            .appendingPathComponent("FirstPartyProviderHTTP-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-http")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let identityKeyStore = InMemoryEstateIdentityKeyStore()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: identityKeyStore, now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }

        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot, descriptor: descriptor,
            serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 7, count: $0) })
        let provider = FirstPartyProviderExecutor()
        let context = RotatingEstateExecutorContext(kit: kit, owner: owner, handle: handle, url: url,
                                                    identityKeyStore: identityKeyStore)
        await provider.installFirstPartyProviderExecutorContext(context)
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        func request(_ sequence: UInt64, _ body: String) -> String? {
            authenticatedRequest(port: port, session: session, sequence: sequence, body: body)
        }

        let initialize = request(1, #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#)
        #expect(statusLine(initialize).contains("200"))
        #expect(initialize?.contains("\"first_party_provider\"") == true)

        let listed = request(2, #"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        #expect(statusLine(listed).contains("200"))
        #expect(listed?.contains("moot_file_memory") == true)
        #expect(listed?.contains("moot_community_contract") == false)
        #expect(listed?.contains("moot_dream") == false)

        let bytesBeforeMismatch = try sqliteBytes(url)
        let undeclared = request(3, #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"content":"must not persist","subject":"bad","location":"test","undeclared":"must reject"}}}"#)
        #expect(undeclared?.contains("Undeclared argument") == true)
        #expect(try sqliteBytes(url) == bytesBeforeMismatch, "fixed-schema refusal must precede any estate mutation")

        let mismatched = request(4, #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":{"contract_version":"0.0.0","aria_supported_version":"v2","capability_digest":"bad"},"arguments":{"content":"must not persist","subject":"bad","location":"test"}}}"#)
        #expect(statusLine(mismatched).contains("200"))
        #expect(mismatched?.contains("matching first_party_provider compatibility record") == true)
        #expect(try sqliteBytes(url) == bytesBeforeMismatch, "compatibility refusal must precede any estate mutation")

        let capture = request(5, #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"content":"stable native capture","subject":"provider readback","location":"HTTP integration"}}}"#)
        let captureObject = try responseObject(capture)
        let captureResult = try #require(captureObject["result"] as? [String: Any])
        let structured = try #require(captureResult["structuredContent"] as? [String: Any])
        let data = try #require(structured["data"] as? [String: Any])
        let memoryID = try #require(data["memory_id"] as? String)

        let read = request(6, #"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"moot_memory_get","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"\#(memoryID)"}}}"#)
        #expect(statusLine(read).contains("200"))
        #expect(read?.contains("stable native capture") == true)
        let recall = request(7, #"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"moot_recall_precise","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"query":"stable native capture"}}}"#)
        #expect(recall?.contains("\"isError\":false") == true)

        try await context.closeActive()
        let stale = request(8, #"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"moot_memory_get","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"\#(memoryID)"}}}"#)
        #expect(stale?.contains("estate_unavailable") == true)

        try await context.reopen()
        let refreshed = request(9, #"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"content":"refreshed daemon estate","subject":"reopen","location":"HTTP integration"}}}"#)
        #expect(statusLine(refreshed).contains("200"))
        #expect(refreshed?.contains("\"isError\":false") == true)
    }

    @Test("authenticated composition aggregates installed Community tools without weakening provider admission")
    func authenticatedCompositionKeepsCommunityAndStableProviderContractsSeparate() async throws {
        let estateID = UUID()
        let descriptor = signedDescriptor(for: estateID)
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor,
            serverName: "ARIA_MCP",
            now: { 1_766_000_000 },
            randomBytes: { Array(repeating: 17, count: $0) }
        )
        let provider = FirstPartyHTTPProvider()
        let communityLog = CommunityInvocationLog()
        let (port, stop) = try startServing(
            makeProviderDispatcher(provider, communityHandler: OneCommunityHandler(log: communityLog)),
            firstPartyAuth: auth
        )
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)

        let listed = authenticatedRequest(
            port: port,
            session: session,
            sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#
        )
        let listedObject = try responseObject(listed)
        let listedResult = try #require(listedObject["result"] as? [String: Any])
        let listedTools = try #require(listedResult["tools"] as? [[String: Any]])
        let listedNames = Set(listedTools.compactMap { $0["name"] as? String })
        #expect(listedNames == ["stable.first_party.http", "moot_community_http_test"])
        #expect(listedTools.count == 2)

        let community = authenticatedRequest(
            port: port,
            session: session,
            sequence: 2,
            body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_community_http_test","arguments":{}}}"#
        )
        let communityObject = try responseObject(community)
        let communityResult = try #require(communityObject["result"] as? [String: Any])
        #expect(communityResult["source"] as? String == "community-http")
        #expect(communityLog.dispatches == 1)
        #expect(await provider.callCount() == 0)

        let missingProviderTuple = authenticatedRequest(
            port: port,
            session: session,
            sequence: 3,
            body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"stable.first_party.http","arguments":{}}}"#
        )
        let missingTupleObject = try responseObject(missingProviderTuple)
        let missingTupleError = try #require(missingTupleObject["error"] as? [String: Any])
        #expect(missingTupleError["code"] as? Int == JSONRPCErrorCode.invalidParams)
        #expect(await provider.callCount() == 0)

        let unknown = authenticatedRequest(
            port: port,
            session: session,
            sequence: 4,
            body: #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"moot_unknown_authenticated_name","arguments":{}}}"#
        )
        let unknownObject = try responseObject(unknown)
        let unknownError = try #require(unknownObject["error"] as? [String: Any])
        #expect(unknownError["code"] as? Int == JSONRPCErrorCode.methodNotFound)
        #expect(await provider.callCount() == 0)

        let publicCall = send(port: port, raw: rawRequest(
            target: "/mcp",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"moot_community_http_test","arguments":{}}}"#
        ))
        let publicObject = try responseObject(publicCall)
        let publicError = try #require(publicObject["error"] as? [String: Any])
        #expect(publicError["code"] as? Int == JSONRPCErrorCode.methodNotFound)
        #expect(communityLog.dispatches == 1)
        #expect(await provider.callCount() == 0)

        let unauthenticated = send(port: port, raw: rawRequest(
            target: "/mcp/first-party",
            headers: [("Content-Type", "application/json")],
            body: #"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"moot_community_http_test","arguments":{}}}"#
        ))
        #expect(statusLine(unauthenticated).contains("401"))
        #expect(communityLog.dispatches == 1)
        #expect(await provider.callCount() == 0)
    }

    @Test("native mutation grammar executes through the real stable provider dispatch")
    func stableProviderAcceptsNativeMutationGrammarAndRetainsWing() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-native-mutations")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }

        func capture(_ subject: String, room: String = "native grammar", wing: String = LocusKit.defaultWingName) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(
                content: "native grammar \(subject)", channel: .actuator, room: room,
                latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
                addedBy: "test", embeddingModelID: "default", sensitivity: .normal, kind: .prose,
                provenanceChannel: .mcpAgent, sourceType: .imported, eventTime: nil,
                exportability: .private_, wing: wing, subject: subject), now: Self.fixtureCaptureInstant)
        }
        let updateTarget = try await capture("update target")
        let withdrawTarget = try await capture("withdraw target")
        let eraseTarget = try await capture("erase target")
        let confirmTarget = try await capture("confirm target")
        let moveTarget = try await capture("move target", room: "old room", wing: "Retained Native Wing")
        let tunnelSource = try await capture("tunnel source")
        let tunnelTarget = try await capture("tunnel target")
        let tunnel = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: LocusKit.defaultWingName, sourceRoom: "native grammar", targetWing: LocusKit.defaultWingName,
            targetRoom: "native grammar", label: "native grammar review", addedBy: "test", sourceDrawerId: tunnelSource.id,
            targetDrawerId: tunnelTarget.id, kind: .validates, originClass: .derived, lifecycle: .proposed), now: Self.fixtureCaptureInstant)
        let fact = try await kit.captureKGFact(handle, subject: "native grammar fact", predicate: "status", object: "active",
                                               sourceDrawerID: updateTarget.id, addedBy: "test", now: Date())

        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor,
                                        serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 13, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        func call(_ sequence: UInt64, _ name: String, _ arguments: String) -> String? {
            authenticatedRequest(port: port, session: session, sequence: sequence,
                body: #"{"jsonrpc":"2.0","id":\#(sequence),"method":"tools/call","params":{"name":"\#(name)","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":\#(arguments)}}"#)
        }
        let initialResponses = [
            call(1, "moot_update_memory", #"{"id":"\#(updateTarget.id)","mutation":"set_subject","subject":"updated through native id"}"#),
            call(2, "moot_withdraw_memory", #"{"id":"\#(withdrawTarget.id)"}"#),
            call(3, "moot_erase_memory", #"{"id":"\#(eraseTarget.id)","confirmed":true}"#),
            call(4, "moot_confirm_memory", #"{"id":"\#(confirmTarget.id)"}"#),
            call(5, "moot_move_memory", #"{"id":"\#(moveTarget.id)","location":"new room"}"#),
        ]
        for response in initialResponses { #expect(response?.contains("\"isError\":false") == true) }
        // The authenticated app session reviews as the trusted user.
        let appAccept = call(6, "moot_review_tunnel", #"{"tunnel_id":"\#(tunnel.id)","verdict":"accept"}"#)
        #expect(appAccept?.contains("\"isError\":false") == true)
        let retireFact = call(7, "moot_retire_fact", #"{"id":"\#(fact.id)"}"#)
        #expect(retireFact?.contains("\"isError\":false") == true)

        let persisted = try await kit.allDrawers(in: handle)
        #expect(persisted.first(where: { $0.id == updateTarget.id })?.subject == "updated through native id")
        #expect(persisted.first(where: { $0.id == withdrawTarget.id })?.state == .withdrawn)
        let erased = try #require(persisted.first(where: { $0.id == eraseTarget.id }))
        #expect(erased.tombstonedAt != nil)
        #expect(erased.content.isEmpty)
        #expect(persisted.first(where: { $0.id == confirmTarget.id })?.confirmation == .userConfirmed)
        let moved = try #require(persisted.first(where: { $0.id == moveTarget.id }))
        let placement = try #require(try await kit.resolveNodeNames(handle, parentNodeIds: [moved.parentNodeId])[moved.parentNodeId])
        #expect(placement.wing == "Retained Native Wing")
        #expect(placement.room == "new room")
        #expect(try await kit.getTunnel(in: handle, id: tunnel.id)?.lifecycle == .active)
        #expect(try await kit.recallKGFacts(handle).contains(where: { $0.id == fact.id }) == false)
    }
}

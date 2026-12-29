// FirstPartyHTTPLaneTests: refusal meta, and the recall policy (miner scope, exportable
// filter, restrictive and no-grant policies, unlock grants) on the stable provider.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@_spi(FirstPartyTestRoot) @testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Armed lane: refusal meta and recall policy

    /// A first-party refusal carries the four-member refusal meta, named by the provider's contract version and catalog digest
    /// (FIRST_PARTY_PROVIDER_INTERFACE §4), not the selected serve's.
    @Test("a first-party refusal carries refusal meta with the provider contract identity")
    func firstPartyRefusalCarriesMeta() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-first-party-refusal-meta")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor,
                                        serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 17, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let missing = authenticatedRequest(port: port, session: session, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_memory_get","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"5f0b8a4e-1c2d-4e3f-8a9b-0c1d2e3f4a5b"}}}"#)
        let result = try #require(try responseObject(missing)["result"] as? [String: Any])
        #expect(result["isError"] as? Bool == true)
        let structured = try #require(result["structuredContent"] as? [String: Any])
        let error = try #require(structured["error"] as? [String: Any])
        #expect(error["code"] as? String == "memory_not_found")
        let meta = try #require(structured["meta"] as? [String: Any])
        #expect(Set(meta.keys) == ["build_id", "capability_digest", "effect", "completeness"])
        #expect(meta["build_id"] as? String == FirstPartyProviderCatalog.contractVersion)
        #expect(meta["capability_digest"] as? String == FirstPartyProviderCatalog.capabilityDigest)
        #expect(meta["effect"] as? String == "read")
        #expect(meta["completeness"] as? String == "incomplete")
    }

    @Test("stable provider exact fact inventory cannot select or retire another miner's facts")
    func stableProviderExactFactInventoryIsMinerScoped() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-miner-scope")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        func anchor(_ subject: String) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: "source anchor \(subject)", channel: .actuator, room: "miners",
                latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
                addedBy: "test", embeddingModelID: "default", sensitivity: .normal, kind: .prose, provenanceChannel: .mcpAgent,
                sourceType: .imported, eventTime: nil, exportability: .private_, wing: LocusKit.defaultWingName, subject: subject), now: Self.fixtureCaptureInstant)
        }
        let calendarAnchor = try await anchor("calendar miner")
        let healthAnchor = try await anchor("health miner")
        let calendarFact = try await kit.captureKGFact(handle, subject: "calendar.event.ev-1", predicate: "scheduled", object: "calendar-owned", sourceDrawerID: calendarAnchor.id, addedBy: "test", now: Date())
        let substringFact = try await kit.captureKGFact(handle, subject: "calendar.event.ev-10", predicate: "scheduled", object: "calendar-substring", sourceDrawerID: calendarAnchor.id, addedBy: "test", now: Date())
        let healthFact = try await kit.captureKGFact(handle, subject: "calendar.event.ev-1", predicate: "scheduled", object: "health-owned", sourceDrawerID: healthAnchor.id, addedBy: "test", now: Date())
        let sourcelessFact = try await kit.captureKGFact(handle, subject: "hand-filed", predicate: "status", object: "sourceless", sourceDrawerID: "", addedBy: "test", now: Date())
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor, serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 11, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let exact = authenticatedRequest(port: port, session: session, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_fact_search","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"source_id_exact":"\#(calendarAnchor.id)","subject_exact":"calendar.event.ev-1","limit":500}}}"#)
        #expect(exact?.contains(calendarFact.id.lowercased()) == true)
        #expect(exact?.contains(substringFact.id.lowercased()) == false)
        #expect(exact?.contains(healthFact.id.lowercased()) == false)
        let retired = authenticatedRequest(port: port, session: session, sequence: 2,
            body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_retire_fact","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"fact_id":"\#(calendarFact.id)"}}}"#)
        #expect(retired?.contains("\"isError\":false") == true)
        let activeIDs = Set(try await kit.recallKGFacts(handle).map(\.id))
        #expect(!activeIDs.contains(calendarFact.id))
        #expect(activeIDs.contains(substringFact.id))
        #expect(activeIDs.contains(healthFact.id))
        let sourceless = authenticatedRequest(port: port, session: session, sequence: 3,
            body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_fact_search","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"source_id_exact":""}}}"#)
        #expect(sourceless?.contains(sourcelessFact.id.lowercased()) == true)
        let legacyRead = authenticatedRequest(port: port, session: session, sequence: 4,
            body: #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"moot_fact_search","first_party_provider":\#(legacyStableProviderCompatibilityJSON()),"arguments":{}}}"#)
        #expect(legacyRead?.contains("\"isError\":false") == true)
        let dishonestLegacy = authenticatedRequest(port: port, session: session, sequence: 5,
            body: #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"moot_fact_search","first_party_provider":\#(legacyStableProviderCompatibilityJSON()),"arguments":{"source_id_exact":""}}}"#)
        #expect(dishonestLegacy?.contains("require FirstPartyProvider 1.1.0") == true)
    }

    @Test("caller-requested exportable recall omits private rows on the stable dispatch path")
    func stableProviderCallerExportableFilterNarrowsRecall() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-export-filter")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        func capture(_ marker: String, _ exportability: AdjectiveExportability) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: "provider-export-filter-signal \(marker)", channel: .actuator, room: "recall",
                latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
                addedBy: "test", embeddingModelID: "default", sensitivity: .normal, kind: .prose, provenanceChannel: .mcpAgent,
                sourceType: .imported, eventTime: nil, exportability: exportability, wing: LocusKit.defaultWingName, subject: marker), now: Self.fixtureCaptureInstant)
        }
        let publicDrawer = try await capture("public", .public_)
        let privateDrawer = try await capture("private", .private_)
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor, serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 12, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        for (sequence, tool) in [(UInt64(1), "moot_memory_search"), (UInt64(2), "moot_recall_precise")] {
            let response = authenticatedRequest(port: port, session: session, sequence: sequence,
                body: #"{"jsonrpc":"2.0","id":\#(sequence),"method":"tools/call","params":{"name":"\#(tool)","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"query":"provider-export-filter-signal","filter":"exportable","limit":20}}}"#)
            #expect(response?.contains("\"isError\":false") == true)
            #expect(response?.lowercased().contains(publicDrawer.id.lowercased()) == true)
            #expect(response?.lowercased().contains(privateDrawer.id.lowercased()) == false)
        }
        // A 1.1.0 caller is admitted, but the list's exportable selector is
        // refused before dispatch, naming the 1.2.0 requirement.
        let priorList = authenticatedRequest(port: port, session: session, sequence: 3,
            body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_memory_list","first_party_provider":\#(priorStableProviderCompatibilityJSON()),"arguments":{"wing":"\#(LocusKit.defaultWingName)","filter":"exportable"}}}"#)
        #expect(priorList?.contains("filter 'exportable' requires FirstPartyProvider 1.2.0") == true)
        // The unfiltered list still runs on the 1.1.0 tuple.
        let priorUnfiltered = authenticatedRequest(port: port, session: session, sequence: 4,
            body: #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"moot_memory_list","first_party_provider":\#(priorStableProviderCompatibilityJSON()),"arguments":{"wing":"\#(LocusKit.defaultWingName)"}}}"#)
        #expect(priorUnfiltered?.contains("\"isError\":false") == true)
        // The current tuple admits the same selector end to end.
        let currentList = authenticatedRequest(port: port, session: session, sequence: 5,
            body: #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"moot_memory_list","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"wing":"\#(LocusKit.defaultWingName)","filter":"exportable"}}}"#)
        #expect(currentList?.contains("\"isError\":false") == true)
        #expect(currentList?.lowercased().contains(publicDrawer.id.lowercased()) == true)
        #expect(currentList?.lowercased().contains(privateDrawer.id.lowercased()) == false)
    }

    @Test("restrictive real provider policy filters direct reads and closes aggregate reads")
    func restrictivePolicyCannotBypassRealProviderReads() async throws {
        let directory = ScratchDirectory.active.appendingPathComponent("FirstPartyProviderPolicy-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-policy")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor, serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 8, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider, recallPolicyAuthority: FixedFirstPartyRecallPolicyAuthority()), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let captured = authenticatedRequest(port: port, session: session, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"content":"private policy row","subject":"private row","location":"policy","exportability":"private"}}}"#)
        let object = try responseObject(captured)
        let result = try #require(object["result"] as? [String: Any])
        let structured = try #require(result["structuredContent"] as? [String: Any])
        let data = try #require(structured["data"] as? [String: Any])
        let memoryID = try #require(data["memory_id"] as? String)
        let bytesBeforeReads = try sqliteBytes(url)
        let get = authenticatedRequest(port: port, session: session, sequence: 2,
            body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_memory_get","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"\#(memoryID)"}}}"#)
        #expect(get?.contains("private policy row") == false)
        let mutation = authenticatedRequest(port: port, session: session, sequence: 3,
            body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_update_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"\#(memoryID)","mutation":"correct_exportability","exportability":"public"}}}"#)
        // The selected v2 sensitivity gate intentionally collapses a hidden
        // target into the same opaque refusal as an absent target.  Pin the
        // wire-level failure.
        #expect(mutation?.contains("\"isError\":true") == true)
        #expect(try sqliteBytes(url) == bytesBeforeReads)
        let aggregateRequests: [(UInt64, String, String)] = [
            (4, "moot_memory_list", #"{"wing":"Agentic Memory"}"#),
            (5, "moot_fact_search", "{}"),
            (6, "moot_read_journal", "{}"),
            (7, "moot_list_lenses", "{}"),
        ]
        for (sequence, name, arguments) in aggregateRequests {
            let response = authenticatedRequest(port: port, session: session, sequence: sequence,
                body: #"{"jsonrpc":"2.0","id":\#(sequence),"method":"tools/call","params":{"name":"\#(name)","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":\#(arguments)}}"#)
            #expect(response?.contains("recall_policy_restricted") == true)
            #expect(response?.contains("private policy row") == false)
        }
        #expect(try sqliteBytes(url) == bytesBeforeReads)
    }

    /// The sensitivity unlock grant reaches the Community path only. A live
    /// `secret` grant on the community-only dispatcher's ledger leaves the
    /// owner's stable-provider calls at their no-grant policy, so the
    /// executor's aggregate reads stay open: a grant never narrows the owner.
    @Test("a live unlock grant leaves the owner's stable-provider aggregate reads open")
    func liveUnlockGrantDoesNotReachTheStableProvider() async throws {
        let directory = ScratchDirectory.active.appendingPathComponent("FirstPartyProviderGrant-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-grant")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor, serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 8, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "1.1.0"),
            communityHandler: NoopCommunityHandler(),
            firstPartyProvider: provider)
        await dispatcher.sensitivityUnlockLedger.grantSecret(now: Date())
        let (port, stop) = try startServing(dispatcher, firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let aggregateRequests: [(UInt64, String, String)] = [
            (1, "moot_memory_list", #"{"wing":"Agentic Memory"}"#),
            (2, "moot_estate_status", "{}"),
            (3, "moot_fact_search", "{}"),
        ]
        for (sequence, name, arguments) in aggregateRequests {
            let response = authenticatedRequest(port: port, session: session, sequence: sequence,
                body: #"{"jsonrpc":"2.0","id":\#(sequence),"method":"tools/call","params":{"name":"\#(name)","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":\#(arguments)}}"#)
            #expect(statusLine(response).contains("200"), "\(name)")
            #expect(response?.contains("recall_policy_restricted") == false,
                    "a live grant does not close the owner's \(name)")
        }
    }

    @Test("no-grant real provider hides rows facts and tunnels before mutation")
    func noGrantPolicyCannotRelabelSecretMemory() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-no-grant")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        func capture(_ content: String, sensitivity: AdjectiveSensitivity) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: content, channel: .actuator, room: "policy",
                latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
                addedBy: "test", embeddingModelID: "default", sensitivity: sensitivity, kind: .prose, provenanceChannel: .mcpAgent,
                sourceType: .imported, eventTime: nil, exportability: .private_, wing: LocusKit.defaultWingName, subject: content), now: Self.fixtureCaptureInstant)
        }
        let secret = try await capture("secret no grant row", sensitivity: .secret)
        let visible = try await capture("visible tunnel endpoint", sensitivity: .normal)
        let fact = try await kit.captureKGFact(handle, subject: "secret subject", predicate: "has", object: "secret fact", sourceDrawerID: secret.id, addedBy: "test", now: Date())
        let tunnel = try await kit.captureTunnel(handle, TunnelCaptureFrame(sourceWing: LocusKit.defaultWingName, sourceRoom: "policy", targetWing: LocusKit.defaultWingName, targetRoom: "policy", label: "secret source proposal", addedBy: "test", sourceDrawerId: secret.id, targetDrawerId: visible.id, kind: .contradicts, originClass: .derived, lifecycle: .proposed), now: Self.fixtureCaptureInstant)
        let descriptor = signedDescriptor(for: handle.estateUUID)
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor, serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 10, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let update = authenticatedRequest(port: port, session: session, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_update_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"memory_id":"\#(secret.id)","mutation":"correct_sensitivity","sensitivity":"normal"}}}"#)
        // Hidden and nonexistent rows remain deliberately indistinguishable.
        #expect(update?.contains("\"isError\":true") == true)
        let retire = authenticatedRequest(port: port, session: session, sequence: 2,
            body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_retire_fact","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"fact_id":"\#(fact.id)"}}}"#)
        #expect(retire?.contains("\"isError\":true") == true)
        let review = authenticatedRequest(port: port, session: session, sequence: 3,
            body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"moot_review_tunnel","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"tunnel_id":"\#(tunnel.id)","decision":"accept"}}}"#)
        #expect(review?.contains("\"isError\":true") == true)
        #expect(try await kit.allDrawers(in: handle).first(where: { $0.id == secret.id })?.adjectiveSensitivity == .secret)
        #expect(try await kit.recallKGFacts(handle).contains(where: { $0.id == fact.id }))
        #expect(try await kit.getTunnel(in: handle, id: tunnel.id)?.lifecycle == .proposed)
        let keystones = authenticatedRequest(port: port, session: session, sequence: 4,
            body: #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"moot_lens_keystones","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"wing":"\#(LocusKit.defaultWingName)","topK":10,"keystoneOnly":false}}}"#)
        #expect(keystones?.lowercased().contains(secret.id.lowercased()) == false)
    }
}

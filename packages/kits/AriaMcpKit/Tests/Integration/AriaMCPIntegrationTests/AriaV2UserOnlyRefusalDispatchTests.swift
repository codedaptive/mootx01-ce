import AriaMCPTestSupport
import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

@Suite struct AriaV2UserOnlyRefusalDispatchTests {
    private func dispatcher() async throws -> ToolDispatcher {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let handle = try EstateHandle(manifest: ManifestValues(
            manifestVersion: "1", schemaVersion: "1", estateUUID: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            estateName: "test", ownerIdentifier: "test", latticeCitation: "test",
            frameworkProfile: "test", frameworkProfileDefinition: "{}",
            zoomWindowLow: 0, zoomWindowHigh: 1, accessPosture: 0,
            provenanceDefaults: 0, activeStorageMode: 0, tablesPresent: "",
            createdAt: now, lastModified: now, bitmapLayoutVersion: "1", provenanceBitmapVersion: "1",
            federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil))
        let dispatcher = ToolDispatcher(
            kit: GeniusLocusKit(), handle: handle, buildSerial: "test", serverIdentity: "agent",
            environment: [:], referenceExpansionLimits: .init(maxBytes: 4096, maxRatio: 10))
        await dispatcher.modeSessionState.applyPreferences(stickyEnabled: true, coachingCalls: 25)
        return dispatcher
    }

    private struct EstateContext: FirstPartyProviderExecutorContext {
        let session: FirstPartyProviderEstateSession
        func currentEstateSession() async throws -> FirstPartyProviderEstateSession { session }
    }

    private struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let proposal: Drawer
        let acceptProposal: Drawer
        let restricted: Drawer
    }

    private func fixture() async throws -> Fixture {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "user-only-tests"),
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        var frame = CaptureFrame(content: "proposal", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
                                 addedBy: "test", embeddingModelID: "test", exportability: .public_, wing: "Memory")
        let proposal = try await kit.capture(handle, frame, now: Date())
        let bitmap = (proposal.adjectiveBitmap & ~(Int64(63) | (Int64(63) << 18)))
            | Int64(State.pending.rawValue) | (Int64(Trust.proposed.rawValue) << 18)
        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(proposal.id)))
        }
        frame.content = "accept proposal"
        let acceptProposal = try await kit.capture(handle, frame, now: Date())
        let acceptBitmap = (acceptProposal.adjectiveBitmap & ~(Int64(63) | (Int64(63) << 18)))
            | Int64(State.active.rawValue) | (Int64(Trust.proposed.rawValue) << 18)
        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(acceptBitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(acceptProposal.id)))
        }
        frame.content = "restricted proposal"
        frame.sensitivity = .restricted
        frame.exportability = .private_
        let restricted = try await kit.capture(handle, frame, now: Date())
        let restrictedBitmap = (restricted.adjectiveBitmap & ~Int64(63)) | Int64(State.pending.rawValue)
        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(restrictedBitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(restricted.id)))
        }
        return Fixture(kit: kit, handle: handle, proposal: proposal, acceptProposal: acceptProposal, restricted: restricted)
    }

    private func assertRefusal(_ result: JSONValue, message: String, path: String, laneIdentity: [String: JSONValue]) {
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(message))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["meta"] == .object(laneIdentity.merging([
            "effect": .string("write"), "completeness": .string("incomplete"),
        ]) { _, new in new }))
        #expect(structured?["error"] == .object([
            "code": .string("invalid_argument"), "message": .string(message), "retryable": .bool(false),
            "data": .object(["code": .string("invalid_argument"), "path": .string(path), "message": .string(message)]),
        ]))
    }

    private func assertUnchangedProposal(_ before: Drawer, _ after: Drawer, state: State = .pending) {
        #expect(before.state == state)
        #expect(before.confirmation != .userConfirmed)
        #expect(after.state == state)
        #expect(after.confirmation != .userConfirmed)
        #expect(after.confirmation == before.confirmation)
        #expect(after.provenance == before.provenance)
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(after == before)
    }

    @Test func userOnlyDereference_refusedConfirmOfProposal_recordsOne() async throws {
        let f = try await fixture()
        let id = try #require(UUID(uuidString: f.proposal.id))
        for tool in ["moot_update_memory", "moot_confirm_memory"] {
            let ledger = RefusalDereferenceLedger()
            let context = AriaV2MemoryOperationContext(estateID: f.handle.estateUUID, callerID: "agent",
                serverIdentity: "agent", now: { Date(timeIntervalSince1970: 1_700_000_000) }, usageLedger: ledger)
            let service = AriaV2MemoryMutations(kit: f.kit, handle: f.handle, context: context)
            var args: [String: JSONValue] = ["memory_id": .string(id.uuidString)]
            if tool == "moot_update_memory" { args["mutation"] = .string("confirm") }
            let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
            #expect(before.trust == .proposed)
            do {
                let result = try await (tool == "moot_update_memory" ? service.update(arguments: .object(args)) : service.confirm(arguments: .object(args)))
                assertRefusal(result, message: "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.",
                              path: tool == "moot_update_memory" ? "$.mutation" : "$.memory_id", laneIdentity: [:])
            } catch {
                Issue.record("Expected refusal envelope for \(tool), got \(error)")
            }
            #expect(await ledger.dereferenced == [[id]])
            let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
            assertUnchangedProposal(before, after)
        }
    }

    @Test func userOnlyDereference_missingOrAboveCeiling_recordsNone() async throws {
        let f = try await fixture()
        for id in [UUID().uuidString, f.restricted.id] {
            for tool in ["moot_update_memory", "moot_confirm_memory"] {
                let ledger = RefusalDereferenceLedger()
                let context = AriaV2MemoryOperationContext(estateID: f.handle.estateUUID, callerID: "agent",
                    serverIdentity: "agent", now: { Date(timeIntervalSince1970: 1_700_000_000) }, usageLedger: ledger)
                let service = AriaV2MemoryMutations(kit: f.kit, handle: f.handle, context: context)
                var args: [String: JSONValue] = ["memory_id": .string(id)]
                if tool == "moot_update_memory" { args["mutation"] = .string("confirm") }
                let before = try await f.kit.drawerById(in: f.handle, rowID: id)
                if id == f.restricted.id {
                    let restricted = try #require(before)
                    #expect(AriaV2MemoryUserOnlyGate.isProposal(state: restricted.state, trust: restricted.trust))
                }
                let result = try await (tool == "moot_update_memory" ? service.update(arguments: .object(args)) : service.confirm(arguments: .object(args)))
                #expect(result.objectValue?["isError"] == .bool(true))
                #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("memory_not_found"))
                #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] != .string("Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."))
                #expect(await ledger.dereferenced == [])
                if id == f.restricted.id {
                    let original = try #require(before)
                    let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.restricted.id))
                    assertUnchangedProposal(original, after)
                }
            }
        }
    }

    @Test func publicConfirmProposalReturnsUserOnlyRefusal() async throws {
        let f = try await fixture()
        let d = ToolDispatcher(kit: f.kit, handle: f.handle, buildSerial: "test", serverIdentity: "agent",
            environment: [:], referenceExpansionLimits: .init(maxBytes: 4096, maxRatio: 10))
        await d.modeSessionState.applyPreferences(stickyEnabled: true, coachingCalls: 25)
        let help = try await d.dispatch(name: "moot_help", arguments: .object([:]))
        let meta = try #require(help.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue)
        let laneIdentity: [String: JSONValue] = ["build_id": .string("test"), "capability_digest": .string(try #require(meta["capability_digest"]?.stringValue))]
        for tool in ["moot_update_memory", "moot_confirm_memory"] {
            var args: [String: JSONValue] = ["memory_id": .string(f.proposal.id)]
            if tool == "moot_update_memory" { args["mutation"] = .string("confirm") }
            let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
            #expect(before.trust == .proposed)
            let result = try await d.dispatch(name: tool, arguments: .object(args))
            assertRefusal(result, message: "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.",
                          path: tool == "moot_update_memory" ? "$.mutation" : "$.memory_id", laneIdentity: laneIdentity)
            let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
            assertUnchangedProposal(before, after)
        }
    }

    @Test(arguments: [
        ("moot_update_memory", "accept"),
        ("moot_update_memory", "confirm"),
        ("moot_confirm_memory", ""),
    ])
    func firstPartyRestrictedAcceptAndConfirmReturnPolicyRefusals(tool: String, mutation: String) async throws {
        let f = try await fixture()
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(EstateContext(session: .init(kit: f.kit, handle: f.handle)))
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: f.handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let call = FirstPartyProviderCallContext(authenticated: FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1, body: Data(), restrictsRecallToExportable: true), identity: identity)
        let target = mutation == "accept" ? f.acceptProposal : f.proposal
        var args: [String: JSONValue] = ["id": .string(target.id)]
        if !mutation.isEmpty { args["mutation"] = .string(mutation) }
        let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: target.id))
        #expect(before.trust == .proposed)
        let result = try await provider.dispatchFirstPartyProviderTool(name: tool, arguments: .object(args), context: call)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("recall_policy_restricted"))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["message"] == .string("The active recall policy does not permit this operation."))
        let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: target.id))
        assertUnchangedProposal(before, after, state: mutation == "accept" ? .active : .pending)
    }

    @Test func managerAcceptsProposedMemory() async throws {
        let f = try await fixture()
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(EstateContext(session: .init(kit: f.kit, handle: f.handle)))
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: f.handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.acceptProposal.id))
        #expect(before.state == .active)
        #expect(before.trust == .proposed)
        let result = try await provider.dispatchFirstPartyProviderTool(name: "moot_update_memory", arguments: .object([
            "memory_id": .string(f.acceptProposal.id), "mutation": .string("accept"),
        ]), context: .managerSession(identity: identity))
        #expect(result.objectValue?["isError"] == .bool(false))
        let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.acceptProposal.id))
        #expect(after.state == .accepted)
    }

    @Test(arguments: ["moot_confirm_memory", "moot_update_memory"])
    func managerConfirmsProposedMemory(_ tool: String) async throws {
        let f = try await fixture()
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(EstateContext(session: .init(kit: f.kit, handle: f.handle)))
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: f.handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let before = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
        #expect(before.state == .pending)
        #expect(before.trust == .proposed)
        var args: [String: JSONValue] = ["memory_id": .string(f.proposal.id)]
        if tool == "moot_update_memory" { args["mutation"] = .string("confirm") }
        let result = try await provider.dispatchFirstPartyProviderTool(name: tool, arguments: .object(args),
            context: .managerSession(identity: identity))
        #expect(result.objectValue?["isError"] == .bool(false))
        let after = try #require(try await f.kit.drawerById(in: f.handle, rowID: f.proposal.id))
        #expect(after.confirmation == .userConfirmed)
    }

    @Test func publicUpdateAcceptReturnsUserOnlyRefusal() async throws {
        let d = try await dispatcher()
        let help = try await d.dispatch(name: "moot_help", arguments: .object([:]))
        let meta = try #require(help.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue)
        let laneIdentity: [String: JSONValue] = ["build_id": .string("test"), "capability_digest": .string(try #require(meta["capability_digest"]?.stringValue))]
        let result = try await d.dispatch(name: "moot_update_memory", arguments: .object([
            "memory_id": .string("11111111-2222-4333-8444-555555555555"), "mutation": .string("accept"),
        ]))
        let message = "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(message))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["meta"] == .object(laneIdentity.merging([
            "effect": .string("write"), "completeness": .string("incomplete"),
        ]) { _, new in new }))
        #expect(structured?["error"] == .object([
            "code": .string("invalid_argument"), "message": .string(message), "retryable": .bool(false),
            "data": .object([
                "code": .string("invalid_argument"), "path": .string("$.mutation"), "message": .string(message),
            ]),
        ]))
    }

    @Test func publicReviewAcceptReturnsUserOnlyRefusal() async throws {
        let d = try await dispatcher()
        let help = try await d.dispatch(name: "moot_help", arguments: .object([:]))
        let meta = try #require(help.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue)
        let laneIdentity: [String: JSONValue] = ["build_id": .string("test"), "capability_digest": .string(try #require(meta["capability_digest"]?.stringValue))]
        let result = try await d.dispatch(name: "moot_review_tunnel", arguments: .object([
            "tunnel_id": .string("11111111-2222-4333-8444-555555555555"), "decision": .string("accept"),
        ]))
        let message = "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(message))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["meta"] == .object(laneIdentity.merging([
            "effect": .string("write"), "completeness": .string("incomplete"),
        ]) { _, new in new }))
        #expect(structured?["error"] == .object([
            "code": .string("invalid_argument"), "message": .string(message), "retryable": .bool(false),
            "data": .object([
                "code": .string("invalid_argument"), "path": .string("$.decision"), "message": .string(message),
                "allowed": .array([.string("endorse"), .string("reject")]),
            ]),
        ]))
    }
}

private actor RefusalDereferenceLedger: AriaV2MemoryUsageLedger {
    private(set) var dereferenced: [[UUID]] = []
    func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {}
    func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
        dereferenced.append(memoryIDs)
    }
}

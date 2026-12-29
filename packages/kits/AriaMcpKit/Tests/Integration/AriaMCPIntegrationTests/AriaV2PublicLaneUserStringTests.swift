import AriaMCPTestSupport
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

@Suite struct AriaV2PublicLaneUserStringTests {
    private func proposal(state: State) async throws -> (FirstPartyProviderEstateSession, Drawer) {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "user-string-tests"),
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "proposal", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test", exportability: .public_, wing: "Memory"), now: Date())
        let bitmap = (drawer.adjectiveBitmap & ~(Int64(63) | (Int64(63) << 18)))
            | Int64(state.rawValue) | (Int64(Trust.proposed.rawValue) << 18)
        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
        }
        return (FirstPartyProviderEstateSession(kit: kit, handle: handle),
                try #require(try await kit.drawerById(in: handle, rowID: drawer.id)))
    }

    private func call(_ lane: String, session: FirstPartyProviderEstateSession, tool: String,
                      arguments: [String: JSONValue]) async throws -> JSONValue {
        if lane == "public" {
            let dispatcher = ToolDispatcher(kit: session.kit, handle: session.handle, buildSerial: "test",
                serverIdentity: "user", environment: [:], referenceExpansionLimits: .init(maxBytes: 4096, maxRatio: 10))
            await dispatcher.modeSessionState.applyPreferences(stickyEnabled: true, coachingCalls: 25)
            return try await dispatcher.dispatch(name: tool, arguments: .object(arguments))
        }
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(ReviewerEstateContext(session: session))
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: session.handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        return try await provider.dispatchFirstPartyProviderTool(name: tool, arguments: .object(arguments),
                                                                context: .managerSession(identity: identity))
    }

    @Test(arguments: ["public", "trusted"])
    func userStringLaneAcceptIsRefused(_ lane: String) async throws {
        let (session, before) = try await proposal(state: .active)
        #expect(before.trust == .proposed)
        let result = try await call(lane, session: session, tool: "moot_update_memory", arguments: [
            "memory_id": .string(before.id), "mutation": .string("accept")])
        let after = try #require(try await session.kit.drawerById(in: session.handle, rowID: before.id))
        if lane == "public" {
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("invalid_argument"))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."))
            #expect(after == before)
        } else {
            #expect(result.objectValue?["isError"] == .bool(false))
            #expect(after.state == .accepted)
        }
    }

    @Test(arguments: [("public", "moot_update_memory"), ("public", "moot_confirm_memory"),
                      ("trusted", "moot_update_memory"), ("trusted", "moot_confirm_memory")])
    func userStringLaneConfirmProposalIsRefused(lane: String, tool: String) async throws {
        let (session, before) = try await proposal(state: .pending)
        #expect(before.trust == .proposed)
        var arguments: [String: JSONValue] = ["memory_id": .string(before.id)]
        if tool == "moot_update_memory" { arguments["mutation"] = .string("confirm") }
        let result = try await call(lane, session: session, tool: tool, arguments: arguments)
        let after = try #require(try await session.kit.drawerById(in: session.handle, rowID: before.id))
        if lane == "public" {
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("invalid_argument"))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."))
            #expect(after == before)
        } else {
            #expect(result.objectValue?["isError"] == .bool(false))
            #expect(after.confirmation == .userConfirmed)
        }
    }

    @Test(arguments: ["public", "trusted"])
    func userStringLaneReviewAcceptIsRefused(_ lane: String) async throws {
        let fixture = try await makeFirstPartyReviewerFixture(policy: .noGrant)
        let result = try await call(lane, session: fixture.session, tool: "moot_review_tunnel", arguments: [
            "tunnel_id": .string(fixture.tunnelID), "decision": .string("accept")])
        let tunnel = try #require(try await fixture.session.kit.getTunnel(in: fixture.session.handle, id: fixture.tunnelID))
        if lane == "public" {
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("invalid_argument"))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."))
            #expect(tunnel.lifecycle == .proposed)
        } else {
            #expect(result.objectValue?["isError"] == .bool(false))
            #expect(tunnel.lifecycle == .active)
        }
    }

    @Test(arguments: ["public", "trusted"])
    func userStringLaneReviewRejectIsAnObjection(_ lane: String) async throws {
        let fixture = try await makeFirstPartyReviewerFixture(policy: .noGrant)
        _ = try await fixture.session.kit.endorseTunnel(in: fixture.session.handle, tunnelID: fixture.tunnelID,
            endorserID: "model", tierLens: .lexicalValue, now: Date())
        let result = try await call(lane, session: fixture.session, tool: "moot_review_tunnel", arguments: [
            "tunnel_id": .string(fixture.tunnelID), "decision": .string("reject")])
        let tunnel = try #require(try await fixture.session.kit.getTunnel(in: fixture.session.handle, id: fixture.tunnelID))
        #expect(result.objectValue?["isError"] == .bool(false))
        if lane == "public" {
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Recorded an objection to the tunnel."))
            #expect(tunnel.lifecycle == .proposed)
        } else {
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Reviewed tunnel."))
            #expect(tunnel.lifecycle == .withdrawn)
        }
    }
}

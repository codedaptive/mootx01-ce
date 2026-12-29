// AriaV2ProposedTunnelParityTests+Review.swift: moot_review_tunnel gates: user accept and reject, and a model reject routed to object_to_tunnel.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

extension AriaV2ProposedTunnelParityTests {
    /// Gate: moot_review_tunnel accept flips the proposed tunnel to active.
    ///
    /// Proof: a proposed tunnel is invisible to connection_search (lifecycle
    /// guard filters it). After accept, connection_search returns 1 — the
    /// tunnel is now active. The confirmation carries no echoed verdict.
    ///
    /// Entry point: AriaV2MemoryMutations.review under the trusted user.
    @Test("review_tunnel accept flips proposed to active")
    func reviewTunnelAcceptFlipsProposedToActive() async throws {
        let dispatcher = try await makeDispatcher()
        let fromID = try await fileMemory(dispatcher, content: "accept-test source")
        let toID   = try await fileMemory(dispatcher, content: "accept-test target")

        // File the proposed link and extract the tunnel_id.
        let linkResult = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID), "to_id": .string(toID),
                "relationship": .string("supports"), "proposed": .bool(true),
            ])
        )
        let linkError = linkResult.objectValue?["isError"]?.boolValue ?? true
        #expect(!linkError, "proposed link must succeed: \(linkResult)")
        let tunnelID = try #require(
            data(linkResult)?["tunnel_id"]?.stringValue,
            "link must carry tunnel_id"
        )

        // Before accept: proposed tunnel is invisible to connection_search.
        let beforeCount = try await connectionCount(dispatcher, memoryID: fromID)
        #expect(beforeCount == 0, "proposed tunnel must be invisible before accept; got \(beforeCount)")

        // Accept: the user settles the proposed link.
        let accept = try await reviewAsUser(dispatcher, tunnelID: tunnelID, decision: "accept")
        let acceptError = accept.objectValue?["isError"]?.boolValue ?? true
        #expect(!acceptError, "accept must succeed: \(accept)")

        #expect(data(accept)?.isEmpty == true)
        #expect(contentText(accept) == "Reviewed tunnel.")

        // After accept: active tunnel is visible to connection_search.
        let afterCount = try await connectionCount(dispatcher, memoryID: fromID)
        #expect(afterCount == 1, "active tunnel must be visible after accept; got \(afterCount)")
    }

    /// Gate: moot_review_tunnel reject marks the proposed tunnel withdrawn.
    ///
    /// The row persists in storage, is marked withdrawn, and is invisible to
    /// search. Proof: after reject, connection_search returns 0 — the withdrawn
    /// tunnel is invisible to search. The confirmation carries no echoed verdict.
    ///
    /// Entry point: AriaV2MemoryMutations.review under the trusted user.
    @Test("review_tunnel reject withdraws proposed tunnel")
    func reviewTunnelRejectWithdrawsProposedTunnel() async throws {
        let dispatcher = try await makeDispatcher()
        let fromID = try await fileMemory(dispatcher, content: "reject-test source")
        let toID   = try await fileMemory(dispatcher, content: "reject-test target")

        // File the proposed link and extract the tunnel_id.
        let linkResult = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID), "to_id": .string(toID),
                "relationship": .string("contradicts"), "proposed": .bool(true),
            ])
        )
        let linkError = linkResult.objectValue?["isError"]?.boolValue ?? true
        #expect(!linkError, "proposed link must succeed: \(linkResult)")
        let tunnelID = try #require(
            data(linkResult)?["tunnel_id"]?.stringValue,
            "link must carry tunnel_id"
        )

        // Before reject: proposed tunnel is invisible to connection_search.
        // This assertion goes red on the stored lifecycle directly — if the proposed
        // lifecycle is not carried, the tunnel lands as active and this count is 1,
        // failing here before the test ever reaches the precondition.
        let beforeCount = try await connectionCount(dispatcher, memoryID: fromID)
        #expect(beforeCount == 0, "proposed tunnel must be invisible before reject; got \(beforeCount)")

        // Reject: the user withdraws the proposed link.
        let reject = try await reviewAsUser(dispatcher, tunnelID: tunnelID, decision: "reject")
        let rejectError = reject.objectValue?["isError"]?.boolValue ?? true
        #expect(!rejectError, "reject must succeed: \(reject)")

        #expect(data(reject)?.isEmpty == true)
        #expect(contentText(reject) == "Reviewed tunnel.")

        // After reject: withdrawn tunnel is invisible to connection_search.
        let afterCount = try await connectionCount(dispatcher, memoryID: fromID)
        #expect(afterCount == 0, "withdrawn tunnel must be invisible after reject; got \(afterCount)")
    }

    /// Gate: moot_review_tunnel reject from a trusted non-user context routes to the
    /// model-objection branch (object_to_tunnel), not the user-verdict branch
    /// (respond_to_tunnel).
    ///
    /// When a standing model endorsement exists, object_to_tunnel returns
    /// withdrawn=false, contested=true — keeping the tunnel proposed so a human
    /// sees the dispute. respond_to_tunnel (the user branch) would return
    /// withdrawn=true regardless of standing endorsements.
    ///
    /// This test: model-1 endorses, then model-2 objects. Since model-1's
    /// endorsement stands, the result is withdrawn=false, contested=true.
    ///
    /// Entry point: ToolDispatcher.dispatch → v2 surface.
    @Test("review_tunnel model reject routes to object_to_tunnel")
    func reviewTunnelModelRejectRoutesToObjectToTunnel() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "proposed-tunnel-model-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let model1 = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "model-1")
        let model2 = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "model-2")
        let dispatcher = model1
        let fromID = try await fileMemory(dispatcher, content: "model-reject source")
        let toID   = try await fileMemory(dispatcher, content: "model-reject target")

        // File proposed link.
        let linkResult = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(fromID), "to_id": .string(toID),
                "relationship": .string("relates"), "proposed": .bool(true),
            ])
        )
        let linkError = linkResult.objectValue?["isError"]?.boolValue ?? true
        #expect(!linkError, "proposed link must succeed: \(linkResult)")
        let tunnelID = try #require(
            data(linkResult)?["tunnel_id"]?.stringValue,
            "link must carry tunnel_id"
        )

        // model-1 endorses. This creates a standing endorsement that object_to_tunnel
        // will preserve when model-2 objects.
        let endorse = try await dispatcher.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(tunnelID),
                "decision": .string("endorse"),
            ])
        )
        let endorseError = endorse.objectValue?["isError"]?.boolValue ?? true
        #expect(!endorseError, "model-1 endorse must succeed: \(endorse)")
        #expect(data(endorse)?["tunnel_id"] == nil)
        #expect(contentText(endorse) == "Endorsed tunnel.")

        // model-2's trusted context objects → model-objection branch.
        let reject = try await model2.dispatch(
            name: "moot_review_tunnel",
            arguments: .object([
                "tunnel_id": .string(tunnelID),
                "decision": .string("reject"),
            ])
        )
        let rejectError = reject.objectValue?["isError"]?.boolValue ?? true
        #expect(!rejectError, "model reject must succeed: \(reject)")
        #expect(data(reject)?["tunnel_id"] == nil)
        #expect(contentText(reject) == "Recorded an objection to the tunnel.")

        // object_to_tunnel with standing model-1 endorsement: withdrawn=false, contested=true.
        // These exact literals must match the Rust gate in
        // aria_v2_wire_parity_tests.rs. Change both or neither.
        #expect(
            data(reject)?["withdrawn"] == .bool(false),
            "model reject with standing endorsement: withdrawn must be false; got: \(String(describing: data(reject)?["withdrawn"]))"
        )
        #expect(
            data(reject)?["contested"] == .bool(true),
            "model reject with standing endorsement: contested must be true; got: \(String(describing: data(reject)?["contested"]))"
        )

        // The tunnel is still proposed (not active, not withdrawn) — invisible to search.
        let afterCount = try await connectionCount(dispatcher, memoryID: fromID)
        #expect(afterCount == 0,
            "contested tunnel must remain invisible to connection_search; got \(afterCount)")
    }
}

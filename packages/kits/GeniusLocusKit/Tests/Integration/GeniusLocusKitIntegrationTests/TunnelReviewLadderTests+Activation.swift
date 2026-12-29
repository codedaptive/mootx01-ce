import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// TunnelReviewLadderTests: human-authoritative activation and the OCC guard against a stale model write.

extension TunnelReviewLadderTests {

    // MARK: - Human-authoritative activation

    @Test("user accept is unchanged and endorse can never activate")
    func userAcceptUnchangedEndorseCannotActivate() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-accept")
        _ = try await plant("the api timeout is 30 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        _ = try await plant("the api timeout is 90 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        let id = try #require(report.proposedTier3IDs.first)

        // A pile of endorsements across families — maximum weight.
        for endorser in ["claude", "apple-onboard", "dream-adjudicator@1"] {
            _ = try await kit.endorseTunnel(
                in: handle, tunnelID: id, endorserID: endorser,
                tierLens: .lexicalValue, now: Self.t0)
        }
        // No vote total activates anything: still proposed.
        let endorsed = try #require(try await estate.getTunnel(id: id))
        #expect(endorsed.lifecycle == .proposed)

        // The user path, unchanged, is the ONLY activation.
        try await estate.respondToTunnel(
            id: id, accept: true, changedBy: "bob", now: Self.t0)
        let active = try #require(try await estate.getTunnel(id: id))
        #expect(active.lifecycle == .active)
        #expect(try TunnelReviewLedger.parse(active.ext).reviewedBy == "bob")

        // And a settled tunnel cannot be endorsed — the ladder only
        // operates on proposals.
        await #expect(throws: LocusKitError.self) {
            _ = try await kit.endorseTunnel(
                in: handle, tunnelID: id, endorserID: "claude",
                tierLens: .lexicalValue, now: Self.t0)
        }
    }

    // MARK: - OCC guard (stale model-write rejection)

    /// Regression test for the OCC guard.
    ///
    /// Scenario: a model computes an endorsed bitmap from a proposed tunnel,
    /// but the user accepts the tunnel before the model's write lands.
    /// `stampTunnelReview` must reject the stale write so the user's
    /// acceptance is not clobbered.
    @Test("stampTunnelReview rejects stale write after user accepts")
    func stampTunnelReviewRejectsStaleWriteAfterUserAccepts() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "occ-guard")
        _ = try await plant("the contract expires in 30 days",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        _ = try await plant("the contract expires in 90 days",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        let id = try #require(report.proposedTier3IDs.first)

        // Read the proposed tunnel to capture the bitmap a model would compute.
        let proposed = try #require(try await estate.getTunnel(id: id))
        #expect(proposed.lifecycle == .proposed)
        let staleBitmap = proposed.withEndorsed().operationalBitmap

        // User accepts — lifecycle moves proposed → active.
        try await estate.respondToTunnel(id: id, accept: true, changedBy: "bob", now: Self.t0)
        let accepted = try #require(try await estate.getTunnel(id: id))
        #expect(accepted.lifecycle == .active)

        // Model tries to write its stale endorsed bitmap — must be rejected.
        await #expect(throws: LocusKitError.tunnelNoLongerProposed(id: id)) {
            try await estate.stampTunnelReview(
                id: id, operationalBitmap: staleBitmap, ext: nil)
        }

        // Tunnel must remain active with no endorsed bit set.
        let after = try #require(try await estate.getTunnel(id: id))
        #expect(after.lifecycle == .active, "user acceptance must not be overwritten")
        #expect(!after.isEndorsed, "stale endorsed bit must not be applied")
    }
}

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

// TunnelReviewLadderTests: the endorsement ledger, endorser idempotency and contested detection.

extension TunnelReviewLadderTests {

    // MARK: - Endorsement ledger

    @Test("endorse sets bit 14, stays proposed, and is idempotent per endorser")
    func endorseIdempotencyAndBit() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-endorse")
        _ = try await plant("the api timeout is 30 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        _ = try await plant("the api timeout is 90 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        let id = try #require(report.proposedTier3IDs.first)

        let first = try await kit.endorseTunnel(
            in: handle, tunnelID: id, endorserID: "claude",
            tierLens: .lexicalValue, now: Self.t0)
        #expect(first.newEndorser)
        #expect(first.distinctEndorsers == 1)
        #expect(!first.contested)

        // Same endorser again: one vote, timestamp refresh only.
        let again = try await kit.endorseTunnel(
            in: handle, tunnelID: id, endorserID: "claude",
            tierLens: .lexicalValue, now: Self.t0.addingTimeInterval(60))
        #expect(!again.newEndorser)
        #expect(again.distinctEndorsers == 1)

        let tunnel = try #require(try await estate.getTunnel(id: id))
        #expect(tunnel.isEndorsed)
        #expect(tunnel.lifecycle == .proposed, "endorsed is NOT a lifecycle case")
        let ledger = try TunnelReviewLedger.parse(tunnel.ext)
        #expect(ledger.endorsements.map(\.by) == ["claude"])
        #expect(ledger.endorsements.first?.atISO == "2023-11-14T22:14:20Z")
    }

    @Test("endorse + model objection = contested, stays proposed, ranked for user attention")
    func contestedDetection() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-contested")
        _ = try await plant("the api timeout is 30 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        _ = try await plant("the api timeout is 90 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        let id = try #require(report.proposedTier3IDs.first)

        _ = try await kit.endorseTunnel(
            in: handle, tunnelID: id, endorserID: "claude",
            tierLens: .lexicalValue, now: Self.t0)
        let objection = try await kit.objectToTunnel(
            in: handle, tunnelID: id, reviewerID: "apple-onboard",
            tierLens: .lexicalValue, now: Self.t0.addingTimeInterval(60))
        #expect(objection.contested)
        #expect(!objection.withdrawn, "a contested proposal stays for the user, not withdrawn")

        let tunnel = try #require(try await estate.getTunnel(id: id))
        #expect(tunnel.isContested)
        #expect(tunnel.isEndorsed)
        #expect(tunnel.lifecycle == .proposed)

        // Contested floats to the top of its tier band in the queue.
        let ledger = try TunnelReviewLedger.parse(tunnel.ext)
        let contestedEntry = ReviewQueueRanking.entry(for: tunnel, ledger: ledger)
        let quiet = ReviewQueueEntry(
            tunnelID: "quiet", tier: 3, contested: false, weight: 5.0,
            recencyISO: "2026-08-07T12:00:00Z")
        let ranked = ReviewQueueRanking.rank([quiet, contestedEntry])
        #expect(ranked.first?.tunnelID == tunnel.id)
    }
}

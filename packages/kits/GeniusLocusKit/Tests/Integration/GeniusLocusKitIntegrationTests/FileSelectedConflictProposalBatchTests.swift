import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

@Suite("Selected conflict proposal batch", .serialized)
struct FileSelectedConflictProposalBatchTests {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    /// The batch's filing instant, apart from the capture instant so the test sees which one stamps the edges.
    static let fileInstant = Date(timeIntervalSince1970: 1_700_000_060)

    private func openEstate(owner: String) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.now)
        let handle = try await kit.open(
            storage: storage, owner: credentials, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        return (kit, handle, try await kit.estate(for: handle))
    }

    private func finding(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, pair: Int
    ) async throws -> TierFinding {
        var ids: [String] = []
        for content in ["Pair \(pair) says yes.", "Pair \(pair) says no."] {
            ids.append(try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "batch-proposal-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "batch-proposal-tests",
                embeddingModelID: "test-model-v1"), now: Self.now).id)
        }
        let ordered = TieredContradictionCore.orderedPair(ids[0], ids[1])
        return TierFinding(
            tier: .typedProven, pairKey: TieredContradictionCore.pairKey(ids[0], ids[1]),
            drawerA: ordered.a, drawerB: ordered.b,
            cueKind: nil, ruleID: "dim.decision.launch_date", ruleVersion: 1, score: nil,
            sourceSnippet: nil, targetSnippet: nil,
            resultID: "result-\(pair)", coordinateDigest: "digest-\(pair)",
            sensitivityCeilingRaw: AdjectiveSensitivity.normal.rawValue)
    }

    @Test func batchFilesAtomically() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "batch-fresh")
        let firstFinding = try await finding(kit, handle, pair: 1)
        let secondFinding = try await finding(kit, handle, pair: 2)
        let first = try #require(try await kit.selectedConflictProposal(
            for: firstFinding, replayIdentity: "aria-v2:first", in: handle))
        let second = try #require(try await kit.selectedConflictProposal(
            for: secondFinding, replayIdentity: "aria-v2:second", in: handle))

        let outcome = try await kit.fileSelectedConflictProposalBatch([first, second], in: handle, now: Self.fileInstant)
        guard case .filed(let results) = outcome else {
            Issue.record("expected filed results, got \(outcome)")
            return
        }
        try #require(results.count == 2)
        guard case .created(let firstTunnel) = results[0],
              case .created(let secondTunnel) = results[1] else {
            Issue.record("expected two created results in input order, got \(results)")
            return
        }
        let tunnels = try await estate.allTunnels().filter { $0.kind == .contradicts }
        #expect(tunnels.count == 2)
        #expect(Set(tunnels.map(\.id)) == Set([firstTunnel.id, secondTunnel.id]))
        #expect(firstTunnel.id != secondTunnel.id)
        let storedFirst = try #require(tunnels.first { $0.id == firstTunnel.id })
        let storedSecond = try #require(tunnels.first { $0.id == secondTunnel.id })
        #expect(storedFirst.lifecycle == .proposed)
        #expect(storedSecond.lifecycle == .proposed)
        #expect(storedFirst.sourceDrawerId == first.sourceDrawerID)
        #expect(storedFirst.targetDrawerId == first.targetDrawerID)
        #expect(storedSecond.sourceDrawerId == second.sourceDrawerID)
        #expect(storedSecond.targetDrawerId == second.targetDrawerID)
        #expect(storedFirst.filedAt == Self.fileInstant)
        #expect(storedSecond.filedAt == Self.fileInstant)
    }

    @Test func staleInputFilesNothing() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "batch-stale")
        let firstFinding = try await finding(kit, handle, pair: 1)
        let secondFinding = try await finding(kit, handle, pair: 2)
        let first = try #require(try await kit.selectedConflictProposal(
            for: firstFinding, replayIdentity: "aria-v2:first", in: handle))
        let second = try #require(try await kit.selectedConflictProposal(
            for: secondFinding, replayIdentity: "aria-v2:second", in: handle))
        try await estate.setSubjectRepresentation(
            drawerId: second.targetDrawerID, subject: "a changed subject",
            pipelineVersion: "batch-proposal-tests", at: Self.now)

        let outcome = try await kit.fileSelectedConflictProposalBatch([first, second], in: handle, now: Self.now)
        #expect(outcome == .stale(index: 1, sourceDrawerID: second.sourceDrawerID, targetDrawerID: second.targetDrawerID))
        #expect(try await estate.allTunnels().filter { $0.kind == .contradicts }.isEmpty)
    }

    @Test func duplicatePairAnswersExisting() async throws {
        for secondIdentity in ["aria-v2:first", "aria-v2:second"] {
            let (kit, handle, estate) = try await openEstate(owner: "batch-duplicate-\(secondIdentity)")
            let pair = try await finding(kit, handle, pair: 1)
            let first = try #require(try await kit.selectedConflictProposal(
                for: pair, replayIdentity: "aria-v2:first", in: handle))
            let second = try #require(try await kit.selectedConflictProposal(
                for: pair, replayIdentity: secondIdentity, in: handle))

            let outcome = try await kit.fileSelectedConflictProposalBatch([first, second], in: handle, now: Self.now)
            guard case .filed(let results) = outcome else {
                Issue.record("expected filed results for \(secondIdentity), got \(outcome)")
                continue
            }
            try #require(results.count == 2)
            guard case .created(let created) = results[0], case .existing(let existing) = results[1] else {
                Issue.record("expected created then existing for \(secondIdentity), got \(results)")
                continue
            }
            #expect(created.id == existing.id)
            let tunnels = try await estate.allTunnels().filter { $0.kind == .contradicts }
            #expect(tunnels.count == 1)
            #expect(tunnels.first?.id == created.id)
        }
    }

    @Test func emptyBatchFilesNothing() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "batch-empty")
        let outcome = try await kit.fileSelectedConflictProposalBatch([], in: handle, now: Self.now)
        #expect(outcome == .filed([]))
        #expect(try await estate.allTunnels().isEmpty)
    }
}

import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: the per-result quality rank stays local to each device, and an artifact pass
// waits for new results, not excluded-only rank changes.

extension P14DerivationSyncTests {
    @Test("the per-result quality rank never syncs: each device stores its own acceptance's rank")
    func qualityRankStaysLocalToEachDevice() async throws {
        let p = try await pair()
        #expect(try await storedRank(p.sa, p.result.resultID) == 1, "the producer's acceptance ranked it 1")
        try await sendAll(p)
        #expect(try await rows(p.sb, "derivation_results").contains { $0["id"] == .text(p.result.resultID) })
        #expect(try await storedRank(p.sb, p.result.resultID) == nil, "the producer's rank is stripped in transit")
        let receiver = DerivationReceiverPolicies(accepted: [acceptancePolicy(p.result, ranks: [p.result.qualityProfileID: 7])])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: receiver, now: now) == .accepted)
        #expect(try await storedRank(p.sb, p.result.resultID) == 7, "the receiver records its own policy's rank")
        #expect(try await storedRank(p.sa, p.result.resultID) == 1)
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("a quality rank a peer sends on a row's first arrival never reaches the stored rank")
    func peerSentQualityRankIsDropped() async throws {
        let p = try await pair()
        // A ships the row (its own rank stripped); before B pulls, the cloud
        // record is rewritten to carry a rank.
        let row = try #require(p.rows["derivation_results"]?.first { $0["id"] == .text(p.result.resultID) })
        _ = try await p.sa.rowStore.deleteSync(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(p.result.resultID)))
        // Written as send() writes: snapshot A's outbox, upsert, then wait for an
        // entry for this row that is not in the snapshot. A count wait is satisfied
        // by a leftover entry, and coalescing defeats it.
        let key = Self.outboxKey(table: "derivation_results", primaryKey: p.result.resultID)
        let before = Set(try await OutboxStore.readBatch(from: p.sa, limit: Int.max).map(\.id))
        _ = try await p.sa.rowStore.upsert(table: "derivation_results", values: row.values,
            conflictColumns: [Self.primaryKeyColumn("derivation_results")])
        try await awaitOwnEntries(p, keys: [key], notIn: before)
        try await pushOwnEntries(p, label: "peerSentQualityRankIsDropped: first ship of derivation_results")
        try await shipRank(p, resultID: p.result.resultID, rank: 99)
        _ = try await p.transport.engineB.pull()
        #expect(try await rows(p.sb, "derivation_results").contains { $0["id"] == .text(p.result.resultID) })
        #expect(try await storedRank(p.sb, p.result.resultID) == nil, "the inbound rank is stripped")
        try await sendAll(p)
        let receiver = DerivationReceiverPolicies(accepted: [acceptancePolicy(p.result, ranks: [p.result.qualityProfileID: 7])])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: receiver, now: now) == .accepted)
        try await shipRank(p, resultID: p.result.resultID, rank: 99)
        _ = try await p.transport.engineB.pull()
        // The row is append-only, so a re-arrival writes nothing: this checks
        // the row is left alone, not the column exclusion (the first half does).
        #expect(try await storedRank(p.sb, p.result.resultID) == 7, "a re-arrival leaves this device's rank alone")
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("an artifact pass waits for new results, not excluded-only local rank changes")
    func artifactPassIgnoresExcludedOnlyChanges() async throws {
        let p = try await pair()
        let before = try await artifactSnapshot(p)
        _ = try await p.sa.rowStore.update(table: "derivation_results",
            values: ["quality_rank": .int(17)],
            where: .eq(Column(table: "derivation_results", name: "id"), .text(p.result.resultID)))
        #expect(try await storedRank(p.sa, p.result.resultID) == 17)
        // The observer drops excluded-only updates, so there is no new outbox
        // entry for this row that a pass can legitimately wait for.
        let rankOnlyKeys = try await changedArtifactKeys(p, since: before)
        try #require(rankOnlyKeys.isEmpty)

        let empty = try DerivationResult(workKey: p.result.workKey, producerDeviceID: "desktop",
            packageID: "empty@1", providerRecipeID: "empty-v1", qualityProfileID: "p14-projection-gate",
            outcome: .completeEmpty, coverage: p.result.coverage, artifactRefs: [],
            createdAt: p.result.createdAt + 1)
        try await DerivationStore(storage: p.sa).stage(empty)
        let key = Self.outboxKey(table: "derivation_results", primaryKey: empty.resultID)
        #expect(try await changedArtifactKeys(p, since: before) == [key])
        try await awaitArtifactPass(p, since: before)
        let queued = try await OutboxStore.readBatch(from: p.sa, limit: Int.max)
        #expect(Set(queued.map { OutboxKey(table: $0.tableName, rowKey: $0.rowKey) }) == [key])
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}

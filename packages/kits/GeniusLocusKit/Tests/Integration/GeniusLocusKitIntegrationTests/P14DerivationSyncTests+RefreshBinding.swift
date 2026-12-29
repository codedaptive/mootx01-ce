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

// P14DerivationSyncTests: a refreshed fact row beside its previous binding is repaired; a row bound to
// another work key is never taken over.

extension P14DerivationSyncTests {
    @Test("a peer that first receives the refreshed fact row beside the previous binding still accepts the new result and repairs the binding")
    func refreshedRowBesidePreviousBindingIsRepaired() async throws {
        let p = try await pair()
        let second = P14CanonicalExtractor(modelID: "canonical-second", confidence: 0.65)
        _ = try await p.a.activateFactExtractor(second, recipeID: "p14-second-recipe", for: p.ah)
        let beforePass = try await artifactSnapshot(p)
        #expect(try await p.a.runFactExtractionBatch(p.ah, limit: 1, now: now.addingTimeInterval(10)).completedSources == 1)
        let refreshed = try #require(try await p.a.acceptedFactDerivation(p.ah, sourceID: p.source.id))
        // B first sees the refreshed fact row (marker = the new result) but the
        // binding as it was before the refresh: each table syncs on its own and
        // the first arrival wins. Delivered whole, then the binding's first
        // arrival is set to the earlier one on B.
        try await awaitArtifactPass(p, since: beforePass)
        try await sendAll(p)
        _ = try await p.transport.engineA.push(); _ = try await p.transport.engineB.pull()
        let factID = try #require(try await rows(p.sb, "kg_facts").compactMap { row -> String? in
            if case .text(let id)? = row["id"] { return id } else { return nil } }.first)
        #expect(try await rows(p.sb, "kg_facts").first { $0["id"] == .text(factID) }?["derivation_result_id"] == .text(refreshed.resultID))
        var earlier = try #require(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(factID) }).values
        earlier["result_id"] = .text(p.result.resultID)
        _ = try await p.sb.rowStore.upsertSync(table: "fact_derivation_bindings", values: earlier, conflictColumns: ["id"])
        #expect(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(factID) }?["result_id"] == .text(p.result.resultID))
        let ranks = [p.result.qualityProfileID: 1, refreshed.qualityProfileID: 2]
        let policies = DerivationReceiverPolicies(accepted: [acceptancePolicy(refreshed, ranks: ranks)])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: refreshed.resultID, policies: policies, now: now) == .accepted)
        #expect(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(factID) }?["result_id"] == .text(refreshed.resultID))
        #expect(try await visible(p).map(\.id) == [factID], "served under the new result")
        let reasons = try await p.b.ensureKGStore(for: p.bh, now: now).auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: factID))
            .compactMap(\.reason).filter { $0.hasPrefix("refreshed by grounded extraction generation") }
        #expect(reasons.count == 1 && reasons.first?.contains("result \(p.result.resultID) -> \(refreshed.resultID),") == true,
            "the reason names the stale binding the repair moved")
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("a row bound to another work key is never taken over: the receiver waits and LocusKit refuses the refresh")
    func rowOfAnotherWorkKeyIsNotTakenOver() async throws {
        let p = try await pair()
        try await sendAll(p)
        let factID = try #require(try await rows(p.sb, "kg_facts").compactMap { row -> String? in
            if case .text(let id)? = row["id"] { return id } else { return nil } }.first)
        // B's binding names a result of another work key (an untyped result,
        // say, where this one is typed).
        var other = try #require(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(factID) }).values
        other["result_id"] = .text("other-work-key-result")
        other["work_key_digest"] = .text("other-work-key")
        _ = try await p.sb.rowStore.upsertSync(table: "fact_derivation_bindings", values: other, conflictColumns: ["id"])
        let before = try await rows(p.sb, "kg_facts").map(\.values)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .waiting)
        // LocusKit's own guard, reached directly with an accepting callback.
        let artifacts = ["canonical-facts-v1": try await canonicalPayload(p.sb, resultID: p.result.resultID)]
        let facts = try GeniusLocusKit.receivedFacts(artifacts).facts
        let context = FactDerivationPublicationContext(resultID: p.result.resultID, workKeyDigest: try p.result.workKey.digest(),
            sourceRevisionDigest: try p.result.workKey.sourceRevision.digest(), expectedContentKind: 0)
        let store = try await p.b.ensureKGStore(for: p.bh, now: now)
        do {
            _ = try await store.refreshTransferredFacts(sourceID: p.source.id, facts: facts, context: context, now: now,
                acceptDerivation: { _, _ in .publish })
            Issue.record("the refresh of a row bound to another work key must be refused")
        } catch LocusKitError.invalidContent(let reason) {
            #expect(reason == "transferred fact bound to another work key")
        }
        #expect(try await rows(p.sb, "kg_facts").map(\.values) == before)
        #expect(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(factID) }?["work_key_digest"] == .text("other-work-key"))
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}

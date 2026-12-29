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

// P14DerivationSyncTests support: the complete-empty replacement and identity-refresh flows, each shared by a
// plain test and its slow-observer gate (P14DerivationSyncTests+EmptyReplacement/+IdentityRefresh.swift).

extension P14DerivationSyncTests {
    /// The complete-empty replacement assertions, shared by the plain test and the slow-observer gate.
    func emptyReplacementFlow(delayedObserver: Bool) async throws {
        let p = try await pair(delayedObserver: delayedObserver)
        defer { Task { await p.observerGate?.open() } }
        try await sendAll(p)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let manual = try await p.b.captureKGFact(p.bh, id: "14000000-0000-4000-8000-000000000099",
            subject: "Jack", predicate: "human-note", object: "confirmed manually", sourceDrawerID: p.source.id,
            addedBy: "human", now: now)
        let higher = "p14-higher-qualified"
        let empty = try DerivationResult(workKey: p.result.workKey, producerDeviceID: "desktop", packageID: "empty@1",
            providerRecipeID: "empty-v1", qualityProfileID: higher, outcome: .completeEmpty,
            coverage: p.result.coverage, artifactRefs: [], createdAt: p.result.createdAt + 1)
        // stage writes the row without quality_rank, with sync already enabled, so
        // the outbox entry it queues is the one that ships. A second write of the
        // row would coalesce with that entry into a fresh one that the push could race.
        let before = Set(try await OutboxStore.readBatch(from: p.sa, limit: Int.max).map(\.id))
        try await DerivationStore(storage: p.sa).stage(empty)
        try await awaitOwnEntries(p, keys: [Self.outboxKey(table: "derivation_results", primaryKey: empty.resultID)],
            notIn: before)
        try await pushOwnEntries(p, label: "emptyReplacement stage")
        _ = try await p.transport.engineB.pull()
        let policy = DerivationReceiverPolicies(accepted: [acceptancePolicy(empty,
            ranks: [p.result.qualityProfileID: 1, higher: 2])])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: empty.resultID, policies: policy, now: now) == .accepted)
        #expect(Set(try await visible(p).map(\.id)) == [manual.id])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: policy, now: now) == .retained)
        #expect(try await DerivationStore(storage: p.sb).accepted(workKey: empty.workKey)?.resultID == empty.resultID)
        #expect(try await rows(p.sb, "kg_facts").count >= 2, "replaced machine rows remain immutable history")
        // The manual capture above left a pending outbox entry on B. enable() arms a
        // background drain when a restart finds one, so push it explicitly first and
        // enable() finds nothing to arm. The assertions below read B's local visibility only.
        _ = try await p.transport.engineB.push()
        let restarted = try await p.transport.restartEngine(p.transport.engineB, storage: p.sb)
        await detachBackgroundDrain(restarted)
        _ = try await restarted.pull()
        #expect(Set(try await visible(p).map(\.id)) == [manual.id])
    }

    /// The identity-refresh assertions, shared by the plain test and the slow-observer gate.
    func identityRefreshFlow(delayedObserver: Bool) async throws {
        let p = try await pair(delayedObserver: delayedObserver)
        defer { Task { await p.observerGate?.open() } }
        try await sendAll(p)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let before = try #require(try await visible(p).first)
        #expect(before.confidenceBand == .certain)

        // A re-extracts under a new recipe: the same claim at a lower confidence.
        let second = P14CanonicalExtractor(modelID: "canonical-second", confidence: 0.65)
        _ = try await p.a.activateFactExtractor(second, recipeID: "p14-second-recipe", for: p.ah)
        let beforePass = try await artifactSnapshot(p)
        #expect(try await p.a.runFactExtractionBatch(p.ah, limit: 1, now: now.addingTimeInterval(10)).completedSources == 1)
        let refreshed = try #require(try await p.a.acceptedFactDerivation(p.ah, sourceID: p.source.id))
        #expect(refreshed.resultID != p.result.resultID)
        let producerFacts = try await p.a.estate(for: p.ah).allKGFacts().filter { $0.sourceDrawerID == p.source.id }
        #expect(producerFacts.map(\.id) == [before.id], "the producer kept the id")

        // Ship what the second pass wrote (sync was enabled before it ran, so
        // its rows sit in A's outbox): the new result and parts, and the
        // refreshed fact, binding and canonical value. Those three rows already
        // exist on B, so B keeps its own copies (append-only); only the result is new.
        try await awaitArtifactPass(p, since: beforePass)
        #expect(try await p.transport.engineA.push().pushed > 0)
        _ = try await p.transport.engineB.pull()
        #expect(try await rows(p.sb, "derivation_results").contains { $0["id"] == .text(refreshed.resultID) })
        let stale = try #require(try await rows(p.sb, "kg_facts").first { $0["id"] == .text(before.id) })
        #expect(stale["derivation_result_id"] == .text(p.result.resultID), "B still holds its own, unrefreshed copy")

        // B's stored canonical value differs from the new artifact's, so the
        // refresh must rewrite it (the canonical half of "the new confidence").
        let canonicalB = try #require(try await FactCanonicalValueStore.values(factIDs: [before.id], rowStore: p.sb.rowStore)[before.id])
        var json = try #require(try JSONSerialization.jsonObject(with: JSONEncoder().encode(canonicalB)) as? [String: Any])
        json["normalizedValue"] = "June 21"
        let altered = try JSONDecoder().decode(KGFactCanonicalValue.self, from: JSONSerialization.data(withJSONObject: json))
        try await FactCanonicalValueStore.insert(altered, factID: before.id, rowStore: p.sb.rowStore)

        let ranks = [p.result.qualityProfileID: 1, refreshed.qualityProfileID: 2]
        let policies = DerivationReceiverPolicies(accepted: [acceptancePolicy(refreshed, ranks: ranks)])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: refreshed.resultID, policies: policies, now: now) == .accepted)
        let canonicalA = try await FactCanonicalValueStore.values(factIDs: [before.id], rowStore: p.sa.rowStore)[before.id]
        #expect(try await FactCanonicalValueStore.values(factIDs: [before.id], rowStore: p.sb.rowStore)[before.id] == canonicalA,
            "the refresh writes the artifact's canonical value")
        let after = try #require(try await visible(p).first)
        #expect(after.id == before.id)
        #expect(after.confidenceBand == .medium)
        #expect(after.extractorModelID == "canonical-second")
        let row = try #require(try await rows(p.sb, "kg_facts").first { $0["id"] == .text(before.id) })
        #expect(row["derivation_result_id"] == .text(refreshed.resultID))
        let binding = try #require(try await rows(p.sb, "fact_derivation_bindings").first { $0["id"] == .text(before.id) })
        #expect(binding["result_id"] == .text(refreshed.resultID))
        let store = try await p.b.ensureKGStore(for: p.bh, now: now)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: before.id))
            .filter { $0.reason?.hasPrefix("refreshed by grounded extraction generation") == true }
        #expect(events.count == 1 && events.first?.actor == "derivation-receiver")
        // A second delivery of the same result is retained and writes nothing.
        let settled = try await rows(p.sb, "kg_facts").map(\.values)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: refreshed.resultID, policies: policies, now: now) == .retained)
        #expect(try await rows(p.sb, "kg_facts").map(\.values) == settled)
        #expect(try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: before.id))
            .filter { $0.reason?.hasPrefix("refreshed by grounded extraction generation") == true }.count == 1)
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}

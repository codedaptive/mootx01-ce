// RecallTombstoneFilterTests+BrainPasses.swift
// RecallTombstoneFilterTests: associate, contradiction, consolidation, vague-recall and bound-rows passes (suite declared in RecallTombstoneFilterTests.swift).

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import SynapseKit
@testable import GeniusLocusKit

extension RecallTombstoneFilterTests {
    // MARK: - Brain passes

    /// `associateSweep` neither probes a tombstoned drawer nor pairs a live one
    /// with it.
    @Test func associateSweepSkipsTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var ids: [String] = []
        for body in ["alpha planted", "beta planted", "gamma planted"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: "minilm-v6",
                modelVersion: "v1", filedAt: now)
            ids.append(drawer.id)
        }
        try await tombstone(ids[0], storage: storage)

        _ = try await kit.associateSweep(in: handle, probeLimit: nil, now: now)
        let pairs = try await (try await kit.estate(for: handle)).allAssociations()
            .compactMap { a -> (String, String)? in
                guard let s = a.sourceDrawerId, let t = a.targetDrawerId else { return nil }
                return (s, t)
            }
        #expect(!pairs.isEmpty, "the two live drawers still pair")
        #expect(!pairs.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "no association touches the tombstoned drawer")
    }

    /// The proximity scan's corpus lane, the rows the corpus provider keeps under its own
    /// model ID, does not pair a live drawer with a tombstoned one. No row sits under the
    /// minilm model here, so the corpus lane is the only lane that can pair anything.
    @Test func associateSweepCorpusLaneSkipsTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.registeredVectorStore(for: handle))
        let corpus = try #require(await kit.corpusKits[handle])
        let corpusModelID = await corpus.modelID
        var ids: [String] = []
        for body in ["alpha corpus planted", "beta corpus planted", "gamma corpus planted"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: corpusModelID,
                modelVersion: "v1", filedAt: now)
            ids.append(drawer.id)
        }
        try await tombstone(ids[0], storage: storage)

        _ = try await kit.associateSweep(in: handle, probeLimit: nil, now: now)
        let pairs = try await (try await kit.estate(for: handle)).allAssociations()
            .compactMap { a -> (String, String)? in
                guard let s = a.sourceDrawerId, let t = a.targetDrawerId else { return nil }
                return (s, t)
            }
        #expect(!pairs.isEmpty, "the two live drawers still pair through the corpus lane")
        #expect(!pairs.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "no corpus-lane association touches the tombstoned drawer")
    }

    /// The contradiction hunt's candidate pass neither probes a tombstoned
    /// drawer nor proposes a pair with it.
    @Test func contradictionCandidatesSkipTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var ids: [String] = []
        for body in ["the meeting is on monday", "the meeting is on tuesday"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: "minilm-v6",
                modelVersion: "v1", filedAt: now)
            ids.append(drawer.id)
        }
        let before = try await kit.contradictionCandidatePairs(
            in: handle, modelID: "minilm-v6", probeLimit: 50, proximityThreshold: 64)
        #expect(before.pairs.contains { $0.a == ids[0] || $0.b == ids[0] })

        try await tombstone(ids[0], storage: storage)
        let after = try await kit.contradictionCandidatePairs(
            in: handle, modelID: "minilm-v6", probeLimit: 50, proximityThreshold: 64)
        #expect(!after.probeIDs.contains(ids[0]), "a tombstoned drawer is not a probe")
        #expect(!after.pairs.contains { $0.a == ids[0] || $0.b == ids[0] },
                "no candidate pair touches the tombstoned drawer")
    }

    /// Capture the cluster and the distinct bodies (the fixture of
    /// ConsolidationCycleTests, so the derived Hamming ceiling separates them),
    /// write every drawer's structural fingerprint, and return the cluster ids.
    /// Capture files at the fixture instant, before the sweeps' age gate.
    private func fingerprintedCluster(kit: GeniusLocusKit, handle: EstateHandle) async throws -> [String] {
        var ids: [String] = []
        for body in clusterBodies { ids.append(try await kit.capture(handle, frame(body, room: "inbox"), now: now.addingTimeInterval(TimeInterval(ids.count))).id) }
        for (i, body) in distinctBodies.enumerated() { _ = try await kit.capture(handle, frame(body, room: "inbox"), now: now.addingTimeInterval(TimeInterval(ids.count + i))) }
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        return ids
    }

    /// The consolidation sweep clusters only live content: a tombstoned member's
    /// fingerprint is neither clustered nor a neighbour, so the vague item it
    /// produces names the three live members only.
    @Test func consolidationClustersOnlyLiveContent() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let ids = try await fingerprintedCluster(kit: kit, handle: handle)
        try await tombstone(ids[0], storage: storage)

        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: Date().addingTimeInterval(91 * 86_400))
        #expect(produced == 1)
        let estate = try await kit.estate(for: handle)
        let vague = try #require(try await estate.allDrawers().first { $0.isVague })
        #expect(Set(try await estate.vagueConstituents(of: vague.id)) == Set(ids.dropFirst()),
                "the tombstoned member is not a constituent")
    }

    /// `vagueRecall` drops a tombstoned vague item from its hop-1 lane probe.
    @Test func vagueRecallDropsTombstonedVagueItem() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        _ = try await fingerprintedCluster(kit: kit, handle: handle)
        _ = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: Date().addingTimeInterval(91 * 86_400))
        let before = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", now: now)
        let vagueID = try #require(before.vagueHits.first?.id)

        try await tombstone(vagueID, storage: storage)
        let after = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", now: now)
        #expect(!after.vagueHits.contains { $0.id == vagueID },
                "a tombstoned vague item is not a hop-1 hit")
    }

    /// The consolidation sweep's fold-in probe does not fold a newly aged drawer into a
    /// tombstoned vague item. The first sweep plants the vague item and the tombstone takes
    /// it out of the probe. The fifth near-cluster body is the fold-in candidate that folds
    /// into the same vague item when it is live (ConsolidationCycleTests.foldInReconsolidation,
    /// ceiling 90).
    @Test func consolidationFoldInSkipsTombstonedVagueItem() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        _ = try await fingerprintedCluster(kit: kit, handle: handle)
        _ = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: Date().addingTimeInterval(91 * 86_400))
        let vague = try #require(try await (try await kit.estate(for: handle)).allDrawers().first { $0.isVague })
        try await tombstone(vague.id, storage: storage)

        let fifth = try await kit.capture(handle, frame(
            "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria still owns the Falcon rollout checklist.",
            room: "inbox"), now: now.addingTimeInterval(TimeInterval(clusterBodies.count + distinctBodies.count)))
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)

        var foldConfig = ConsolidationConfig()
        foldConfig.hammingCeiling = 90
        let report = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: Date().addingTimeInterval(92 * 86_400), config: foldConfig)
        #expect(report.foldIns == 0, "no fold-in targets the tombstoned vague item")
        let folded = try await (try await kit.estate(for: handle)).getDrawers(ids: [fifth.id])
        #expect(folded.first?.representedByVague != true,
                "the fifth drawer is not represented by the tombstoned vague item")
    }

    /// `boundRows`, the row loader every ComposedRecall column scores, drops a tombstoned
    /// drawer among the ids it is given before the row load.
    @Test func boundRowsDropsTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let victim = try await kit.capture(handle, frame("alpha bound victim"), now: now)
        let kept = try await kit.capture(handle, frame("beta bound kept"), now: now.addingTimeInterval(1))
        try await tombstone(victim.id, storage: storage)

        let rows = try await kit.boundRows(handle, ids: [victim.id, kept.id], filter: .unconfirmed)
        #expect(rows.map(\.id) == [kept.id], "the tombstoned drawer is not a bound row")
    }
}

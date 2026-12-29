// ConsolidationCycleTests+ShrinkageAndFoldIn.swift
// ConsolidationCycleTests: AC-2 Fast Recall shrinkage, fold-in, defrag and regeneration (suite declared in ConsolidationCycleTests.swift).

import Testing
import struct ContextDistillLib.ReferenceExpansionLimits
import MootProductIdentity
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

extension ConsolidationCycleTests {
    // MARK: - AC-2: Fast Recall shrinkage

    @Test("AC-2: default recall excludes represented constituents, admits the vague item")
    func fastRecallShrinkage() async throws {
        let (kit, handle, clusterIDs, aged, produced) = try await consolidatedEstate()
        #expect(produced == 1)
        let recalled = try await kit.recall(handle, RecallFrame(
            filterChain: [],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        ), now: aged)
        let recalledIDs = Set(recalled.map(\.id))
        for id in clusterIDs {
            #expect(!recalledIDs.contains(id),
                    "represented constituent must be excluded from Fast Recall")
        }
        let hasVague = recalled.contains(where: \.isVague)
        #expect(hasVague, "the vague item participates in Fast Recall")
        let everything = try await kit.recall(handle, RecallFrame(
            filterChain: [.recallTier(.all)],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        ), now: aged)
        #expect(everything.count - recalled.count == clusterIDs.count)
    }

    // MARK: - §5.1 fold-in

    @Test("fold-in: a newly-aged neighbor joins the existing vague item's own lineage")
    func foldInReconsolidation() async throws {
        let (kit, handle, clusterIDs, aged, produced) = try await consolidatedEstate()
        #expect(produced == 1)

        // A fifth similar item arrives after the first consolidation…
        let fifthID = try await captureItem(
            body: "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria still owns the Falcon rollout checklist.",
            kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: aged.addingTimeInterval(3_600))

        // …and ages past the gate before the next maintenance window.
        let aged2 = aged.addingTimeInterval(92 * 86_400)
        // Explicit D4 ceiling (configured wins — the ratified alternative to
        // per-sweep derivation): the combined-distillate fingerprint sits
        // ~59 bits from a member's per-item fingerprint on this fixture in
        // BOTH ports (word segmentation is space-only with empties dropped in
        // both twins; the provisioned system seeds also tighten the DERIVED
        // p10 below it). 90 pins the fold MECHANICS with margin AND fails if
        // the ports' combined renderings ever diverge again — twin-aligned
        // with the Rust suite.
        var foldConfig = ConsolidationConfig()
        foldConfig.hammingCeiling = 90
        let report = try await kit.consolidationSweepReport(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged2,
            config: foldConfig)
        #expect(report.foldIns == 1, "the neighbor folds into the existing vague item")

        // The active vague version carries the ENLARGED constituent set; the
        // prior version is superseded in the SAME lineage (§3.3 containment).
        let v2 = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", now: aged2)
        #expect(v2.vagueHits.count == 1, "exactly one ACTIVE vague version")
        let enlarged = try await (try await kit.estate(for: handle))
            .vagueConstituents(of: v2.vagueHits[0].id)
        #expect(Set(enlarged) == Set(clusterIDs + [fifthID]))
        let folded = try await (try await kit.estate(for: handle)).getDrawers(ids: [fifthID])
        #expect(folded.first?.representedByVague == true)
    }

    @Test("§5.2 defrag = cascade + re-consolidate; constituents never orphaned")
    func defragRecomposes() async throws {
        let (kit, handle, clusterIDs, aged, produced) = try await consolidatedEstate()
        #expect(produced == 1)
        let hit = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", now: aged)
        let vagueID = try #require(hit.vagueHits.first?.id)

        let report = try await kit.defragVagueItem(
            handle: handle,
            vagueDrawerID: vagueID,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(86_400))
        // The expunge seals one "tombstone" audit event on the vague row, carrying
        // the defrag reason. Read it back through the handle-scoped audit read.
        let vagueTrail = try await kit.auditTrail(in: handle, rowID: vagueID)
        let tombstones = vagueTrail.filter { $0.verb == "tombstone" }
        try #require(tombstones.count == 1, "exactly one tombstone event on the expunged vague row")
        #expect(tombstones[0].reason == "defrag: cluster drift exceeded the D10 threshold")
        #expect(report.newVagueItems == 1, "the reverted pool re-consolidates")

        let estate = try await kit.estate(for: handle)
        let constituents = try await estate.getDrawers(ids: clusterIDs)
        let allRepresented = constituents.allSatisfy(\.representedByVague)
        #expect(allRepresented, "constituents are represented by the REBUILT vague item")
        let rebuilt = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", now: aged)
        #expect(rebuilt.vagueHits.count == 1)
        #expect(rebuilt.vagueHits[0].id != vagueID, "the drifted vague item was expunged")
    }

    @Test("consolidation and defrag render under the estate's installed limits")
    func regenerationUsesInstalledReferenceExpansionLimits() async throws {
        // Slow by fixture, not by the body size: the time is the fixed cost of the
        // consolidated estate (a provisioned estate with a deterministic embedding
        // model, six captures, a fingerprint pass, and the consolidation sweep),
        // then two defrag regenerations (tiny limits, then default limits) and two
        // oracle distillations. The review block is already one line repeated.
        // Preserve the entity-rich Falcon cluster and its distinct source bodies.
        // One long review block appended to every body repeats across the four
        // constituents, which is all the reference compaction needs to make the
        // expansion limits observable. A longer repeated block proves nothing
        // more and only slows every regeneration the test performs.
        let line = "The quarterly review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n"
        let review = "## Review\n" + line
        let bodies = clusterBodies.map { $0 + "\n\n" + review }
        var config = ConsolidationConfig()
        // Four constituents exceed this bound, exercising both per-piece and
        // final rendering without a large cross-source sentence matrix.
        config.largeClusterFallback = 2
        let (kit, handle, clusterIDs, aged, produced) = try await consolidatedEstate(bodies: bodies, config: config)
        try #require(produced == 1, "the Falcon fixture must cluster before testing rendering")
        let estate = try await kit.estate(for: handle)
        let recalled = try await kit.recall(handle, RecallFrame(
            filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc), now: aged)
        let original = try #require(recalled.first(where: { $0.isVague }))
        let constituentIDs = try await estate.vagueConstituents(of: original.id)
        #expect(Set(clusterIDs) == Set(constituentIDs))
        let constituents = try await estate.getDrawers(ids: constituentIDs)
            .sorted { ($0.filedAt, $0.id) < ($1.filedAt, $1.id) }
        let uncompacted = constituents.map(\.content).joined(separator: "\n")
        // Match D7's capture-ordered pieces and final inline rendering, using
        // the public helper as an oracle independent of the estate's policy lookup.
        func expectedRendering(limits: ReferenceExpansionLimits) -> String {
            let pieces = constituents.map { GeniusLocusKit.distilledRendering(of: $0.content, limits: limits) }
            return GeniusLocusKit.distilledRendering(of: pieces.joined(separator: "\n"), limits: limits)
        }
        let tiny = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 1)
        let expectedTiny = expectedRendering(limits: tiny)
        let expectedDefault = expectedRendering(limits: DutyLimits().referenceExpansionLimits)
        #expect(expectedTiny == uncompacted)
        #expect(expectedDefault.utf8.count < expectedTiny.utf8.count, "the fixture must discriminate expansion limits")
        #expect(original.content == expectedDefault)

        await kit.configureDutyLimits(DutyLimits(referenceExpansionLimits: tiny), for: handle)
        let report = try await kit.defragVagueItem(
            handle: handle, vagueDrawerID: original.id,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(86_400), config: config)
        #expect(report.newVagueItems == 1)
        let rebuiltRows = try await kit.recall(handle, RecallFrame(
            filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc), now: aged.addingTimeInterval(86_400))
        let rebuilt = try #require(rebuiltRows.first(where: { $0.isVague }))
        #expect(rebuilt.content == expectedTiny, "tiny per-handle limits must preserve the entire combined source")

        await kit.configureDutyLimits(DutyLimits(), for: handle)
        let compactReport = try await kit.defragVagueItem(
            handle: handle, vagueDrawerID: rebuilt.id,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(2 * 86_400), config: config)
        #expect(compactReport.newVagueItems == 1)
        let compactRows = try await kit.recall(handle, RecallFrame(
            filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc), now: aged.addingTimeInterval(2 * 86_400))
        let compact = try #require(compactRows.first(where: { $0.isVague }))
        #expect(compact.content == expectedDefault)
    }
}

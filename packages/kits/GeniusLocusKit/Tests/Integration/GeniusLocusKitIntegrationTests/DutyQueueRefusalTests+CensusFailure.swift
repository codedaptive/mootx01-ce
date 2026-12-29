import Foundation
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

@Test(.scratchDirectory, arguments: [
    (kind: DutyKind.subjectBackfill, table: "drawers", reason: "duty subject-backfill: debt count: invalid query: count: table drawers not found"),
    (kind: DutyKind.wingLexicon, table: "nodes", reason: "duty wing-lexicon: wing lexicon debt: invalid query: query: table nodes not found"),
    (kind: DutyKind.roomTopics, table: "nodes", reason: "duty room-topics: room topic debt: invalid query: query: table nodes not found"),
    (kind: DutyKind.retrainBasis, table: "corpus_provider_basis_meta", reason: "duty retrain-basis: retrain debt: "),
    (kind: DutyKind.spanEncode, table: "drawers", reason: "duty span-encode: debt count: "),
    (kind: DutyKind.spanEncode, table: "queuekit_jobs", reason: "duty span-encode: centroid debt: "),
    (kind: DutyKind.latticeScore, table: "drawers", reason: "duty lattice-score: lattice debt: invalid query: query: table drawers not found"),
    (kind: DutyKind.latticeScore, table: "estate_preferences", reason: "duty lattice-score: lattice upgrade debt: "),
    (kind: DutyKind.chestRebin, table: "container_fingerprints", reason: "query: table container_fingerprints not found")
])
func dutyDebtReportsCensusFailure(_ row: (kind: DutyKind, table: String, reason: String)) async throws {
    let now = Date(timeIntervalSince1970: 1_800_000_000)
    let kit: GeniusLocusKit
    let handle: EstateHandle
    if row.kind == .retrainBasis {
        (kit, handle) = try await openRetrainEstate(TestScratch.directory, owed: true, now: now)
    } else if row.kind == .spanEncode {
        (kit, handle) = try await openDrainEstate(TestScratch.directory, drawers: 0, now: now)
    } else {
        (kit, handle) = try await openEstate(owner: "duty-debt-failure-\(row.kind.rawValue)")
    }
    if row.kind == .subjectBackfill {
        try await kit.registerSubjectProducer(DutySubjectProducer(), for: handle)
    } else if row.kind == .wingLexicon || row.kind == .roomTopics {
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
    } else if row.kind == .retrainBasis {
        try #require(try await kit.reindexCorpus(handle: handle, now: now))
    } else if row.kind == .spanEncode, row.table == "queuekit_jobs" {
        let vectors = try #require(await kit.registeredVectorStore(for: handle))
        await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: DrainStubEncoder()),
            spanVectors: SynapseSpanVectorReader(store: vectors), for: handle)
    } else if row.kind == .latticeScore {
        let catalog = LatticeLabelCatalog(catalogID: "duty-test", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [])
        let policy = LatticeScorePolicy(catalogID: "duty-test", policyRevision: "v1",
            qualityRanks: ["test": 1], minimumScoreByProfile: ["test": 0.8])
        try await kit.activateLatticeScorer(.init(scorer: DutyLatticeScorer(), catalog: catalog, policy: policy), for: handle)
        if row.table == "estate_preferences" {
            try await kit.setFeaturePreference(.init(taskID: "lattice-score"), for: handle, now: now)
        }
    }
    if row.table == "queuekit_jobs" {
        try await dropDutyQueueTable(kit: kit, handle: handle)
    } else {
        try await dropDutyFixtureTable(row.table, kit: kit, handle: handle)
    }
    if row.kind == .chestRebin {
        await #expect(throws: StorageError.invalidQuery(detail: row.reason)) {
            try await kit.dutyDebt(row.kind, in: handle, now: now)
        }
    } else if row.kind == .retrainBasis || row.kind == .spanEncode || row.table == "estate_preferences" {
        do {
            _ = try await kit.dutyDebt(row.kind, in: handle, now: now)
            Issue.record("expected wrapped debt failure")
        } catch GeniusLocusKitError.underlyingEstateFailure(let reason) {
            #expect(reason.hasPrefix(row.reason))
        } catch {
            Issue.record("expected wrapped debt failure, got \(error)")
        }
    } else {
        await #expect(throws: GeniusLocusKitError.underlyingEstateFailure(reason: row.reason)) {
            try await kit.dutyDebt(row.kind, in: handle, now: now)
        }
    }
    try await kit.close(handle)
}

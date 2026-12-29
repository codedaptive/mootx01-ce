// ShadowReclaimGuardEngineTests.swift
//
// CORPUSKIT_SPEC B-30 (owned building shadows), the engine reindex owner.
// The engine owns the model ID of every trainable slot; here that is
// `random-indexing-v1`.
//
//   T1  engine resume: a reindex that completes resumes the orphan at G and publishes
//       G, not G + 1. The ghost row does not survive, and every active document is
//       served at the serving generation.
//   T2  engine abandon: a budget-skipped reindex abandons the orphan it found. No
//       building entry remains, serving stays at S, and no row is left at G.
//   T3  foreign shadows: an orphan for a model no slot owns survives a completed
//       reindex. It is still listed building at its G, and its row is untouched.
//   T4  engine throw after resume: a reindex that resumes the orphan and then throws
//       during training ends the resumed shadow before the error reaches the caller.
//   T5  skip path abandon failure: a training skip whose abandon fails throws the
//       abandon's error. It does not return the skip report over a shadow left building.
//   T6  engine throw after begin: a reindex that finds no orphan, begins the RI shadow,
//       and throws during training ends the shadow it began before the error is rethrown.
//
// T1 to T4 each run two processes on one on-disk estate. Process 1 publishes the first
// generation S and leaves the orphan. Process 2 reopens the estate and runs the owner.
// T5 and T6 run one process on a fresh on-disk estate.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("ShadowReclaimGuard engine owner: B-30 reindex resumes, abandons, and leaves foreign shadows",
       .serialized, .scratchDirectory)
struct ShadowReclaimGuardEngineTests {

    /// SPEC B-30; twin: rust/tests/shadow_reclaim_guard_engine_tests/failed_reindex.rs T12.
    @Test func t12FailedReindexBeforeResumeAbandonsTheOrphan() async throws {
        let estate = ShadowGuardEstate(name: "listing-fault")
        let source = ListingFaultSource(await makeSource())
        let staged = try await stageEngineEstate(estate, source: source, orphanModelID: Self.riModelID)
        let storage = try await runBlockingTestWork { try estate.open() }
        let engine = try await shadowGuardRIEngine(storage, source: source)
        #expect(try await shadowGuardBuilding(storage)[Self.riModelID] == staged.orphan)
        await source.arm()
        await #expect(throws: ListingFailure.self) {
            _ = try await engine.reindex(now: Self.engineNow, budget: RetrainingBudget(maxDocuments: 3, maxSweeps: 30))
        }
        #expect(try await shadowGuardBuilding(storage)[Self.riModelID] == nil)
        #expect(try await shadowGuardServing(storage, modelID: Self.riModelID) == staged.serving)
        await storage.close()
    }

    // MARK: T1

    /// The reindex that completes after a reopen resumes the RI orphan: the serving
    /// generation becomes G (the orphan's own number), so the owner publishes the
    /// generation it found rather than allocating a new one. The ghost row, which the
    /// orphan wrote and no document owns, must not be served.
    @Test("T1 engine reindex resumes the orphan: serving becomes G, not G + 1, and the ghost is not served")
    func t1EngineReindexResumesOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t1")
        let source = await makeSource()
        let staged = try await stageEngineEstate(estate, source: source, orphanModelID: Self.riModelID)
        #expect(staged.serving == 1,
                "precondition: the first reindex publishes serving generation 1; got \(staged.serving)")
        #expect(staged.orphan == staged.serving + 1,
                "precondition: the orphan's generation is serving + 1; got G=\(staged.orphan)")

        let storage = try await runBlockingTestWork { try estate.open() }
        // The precondition reads `vector_generations` before the engine opens its
        // schema on this fresh instance, so VectorStore's declaration is registered
        // on it first (S-205; no DDL, no ledger write).
        try await storage.openExisting(schema: VectorStore.schemaDeclaration)
        #expect(try await shadowGuardBuilding(storage)[Self.riModelID] == staged.orphan,
                "precondition: the orphan is still listed building after the reopen")

        let engine = try await shadowGuardRIEngine(storage, source: source)
        try await engine.reindex(now: Self.engineNow)

        let building = try await shadowGuardBuilding(storage)
        #expect(building[Self.riModelID] == nil,
                "B-30: a completed reindex ends the RI building shadow; building = \(building)")

        let serving = try await shadowGuardServing(storage, modelID: Self.riModelID)
        #expect(serving == staged.orphan,
                "B-30: the resumed build publishes G=\(staged.orphan); serving generation is \(serving)")

        let served = Set(try await shadowGuardVectorItemIDs(
            storage, modelID: Self.riModelID, generation: serving))
        #expect(!served.contains("ghost"),
                "B-30: resumption empties G before re-deriving, so the ghost has no row at the serving generation")
        #expect(served == Set(Self.engineDocumentIDs),
                "every active document is served at the serving generation; got \(served.sorted())")
        await storage.close()
    }

    // MARK: T2

    /// A reindex that the budget skips never reaches the trainable write path. It must
    /// still end the orphan the owner found. The serving generation stays at S, and no
    /// row is left at the orphan's G, so nothing half-built can be read later.
    @Test("T2 budget-skipped reindex abandons the orphan: no building entry, serving unchanged, no rows at G")
    func t2BudgetSkippedReindexAbandonsOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t2")
        let source = await makeSource()
        let staged = try await stageEngineEstate(estate, source: source, orphanModelID: Self.riModelID)

        let storage = try await runBlockingTestWork { try estate.open() }
        let engine = try await shadowGuardRIEngine(storage, source: source)
        let report = try await engine.reindex(
            now: Self.engineNow, budget: RetrainingBudget(maxDocuments: 2, maxSweeps: 30))
        #expect(report.completedModelIDs.isEmpty,
                "precondition: a document-limit skip completes no model; got \(report.completedModelIDs)")
        #expect(report.skippedModelIDs[Self.riModelID] == .documentLimit(actual: 3, limit: 2),
                "precondition: the three-document corpus exceeds the two-document limit")

        let building = try await shadowGuardBuilding(storage)
        #expect(building[Self.riModelID] == nil,
                "B-30: a budget-skipped reindex abandons the orphan it found; building = \(building)")

        let serving = try await shadowGuardServing(storage, modelID: Self.riModelID)
        #expect(serving == staged.serving,
                "B-30: an unfinished owner leaves the serving generation at \(staged.serving); got \(serving)")

        let rowsAtOrphan = try await shadowGuardVectorItemIDs(
            storage, modelID: Self.riModelID, generation: staged.orphan)
        #expect(rowsAtOrphan.isEmpty,
                "B-30: abandon deletes the orphan's rows; rows at G=\(staged.orphan): \(rowsAtOrphan)")
        await storage.close()
    }

    // MARK: T3

    /// The reindex owns only the models its slots name. An orphan for a foreign model
    /// must survive a completed reindex with its registry entry and its row unchanged.
    @Test("T3 an orphan for a model no slot owns survives a completed reindex, still building at its G")
    func t3ForeignOrphanSurvivesCompletedReindex() async throws {
        let estate = ShadowGuardEstate(name: "t3")
        // Two disjoint documents train RI; the assertion concerns only the foreign orphan.
        let source = ShadowGuardContentSource()
        await source.put(id: "doc-1", text: "brown fox")
        await source.put(id: "doc-2", text: "machine learning")
        let staged = try await stageEngineEstate(estate, source: source, orphanModelID: Self.foreignModelID)

        let storage = try await runBlockingTestWork { try estate.open() }
        let engine = try await shadowGuardRIEngine(storage, source: source)
        try await engine.reindex(now: Self.engineNow)

        let building = try await shadowGuardBuilding(storage)
        #expect(building == [Self.foreignModelID: staged.orphan],
                "B-30: the reindex ends only the models its slots own; building = \(building)")

        let foreignRows = try await shadowGuardVectorItemIDs(
            storage, modelID: Self.foreignModelID, generation: staged.orphan)
        #expect(foreignRows == ["ghost"],
                "the foreign orphan's row is untouched; rows at G=\(staged.orphan): \(foreignRows)")
        await storage.close()
    }

}

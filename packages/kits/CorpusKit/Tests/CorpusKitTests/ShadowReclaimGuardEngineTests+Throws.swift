// ShadowReclaimGuardEngineTests: throws tests. The suite and its traits are declared in ShadowReclaimGuardEngineTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowReclaimGuardEngineTests {
    // MARK: T4
    /// Process 2 resumes the RI orphan, so the reindex owns a building shadow at G. The
    /// next record(for:) call throws during training, after the resume. The reindex's
    /// catch must end the resumed shadow before the error reaches the caller.
    @Test("T4 engine reindex that throws after resuming the orphan leaves no building RI shadow")
    func t4EngineThrowAfterResumeLeavesNoBuildingShadow() async throws {
        let estate = ShadowGuardEstate(name: "t4")
        let source = await makeFaultingSource()
        let staged = try await stageEngineEstate(estate, source: source, orphanModelID: Self.riModelID)

        let storage = try await runBlockingTestWork { try estate.open() }
        // As in T1: register VectorStore's declaration on the fresh instance before
        // the precondition reads `vector_generations` (S-205).
        try await storage.openExisting(schema: VectorStore.schemaDeclaration)
        #expect(try await shadowGuardBuilding(storage)[Self.riModelID] == staged.orphan,
                "precondition: the RI orphan is still listed building after the reopen")

        let engine = try await shadowGuardRIEngine(storage, source: source)
        await source.armFault()
        await #expect(throws: (any Error).self) {
            try await engine.reindex(now: Self.engineNow)
        }

        let building = try await shadowGuardBuilding(storage)
        #expect(building[Self.riModelID] == nil,
                "B-30: a reindex that throws after resuming ends the RI building shadow; building = \(building)")
        await storage.close()
    }

    // MARK: T6
    /// No orphan is found, so the reindex begins the RI shadow itself and then throws
    /// during training. Nothing else owns that shadow: the reindex's own catch must end it.
    @Test("T6 engine reindex that throws after beginning a shadow leaves no building RI shadow")
    func t6EngineThrowAfterBeginLeavesNoBuildingShadow() async throws {
        let estate = ShadowGuardEstate(name: "t6")
        let storage = try await runBlockingTestWork { try estate.open() }
        let source = await makeFaultingSource()

        let engine = try await shadowGuardRIEngine(storage, source: source)
        await source.armFault()
        await #expect(throws: (any Error).self) {
            try await engine.reindex(now: Self.engineNow)
        }

        let building = try await shadowGuardBuilding(storage)
        #expect(building[Self.riModelID] == nil,
                "B-30: a reindex that throws after beginning ends the shadow it began; building = \(building)")
        await storage.close()
    }

    // MARK: T5
    /// A budget whose training is cancelled takes the skip path, which abandons the shadow
    /// the reindex began. The storage fault makes that abandon fail. The failure must reach
    /// the caller as the thrown error. Returning the skip report would hide a shadow left
    /// building (B-30).
    @Test("T5 a training skip whose abandon fails throws the abandon's error, not the skip report")
    func t5SkipPathAbandonFailureThrows() async throws {
        let estate = ShadowGuardEstate(name: "t5")
        let storage = try await runBlockingTestWork { try estate.open() }
        let cell = FaultCell(table: "vector_generations")
        let faulting = FaultingStorage(wrapping: storage, cell: cell)
        let source = SkipPathFaultSource(inner: await makeSource(), cell: cell)

        let engine = try await shadowGuardRIEngine(faulting, source: source)
        await #expect(throws: StorageError.backendUnavailable(reason: "INJECTED_SKIP_ABANDON_FAULT")) {
            _ = try await engine.reindex(
                now: Self.engineNow, budget: RetrainingBudget(maxDocuments: 3, maxSweeps: 30))
        }
        await storage.close()
    }
}

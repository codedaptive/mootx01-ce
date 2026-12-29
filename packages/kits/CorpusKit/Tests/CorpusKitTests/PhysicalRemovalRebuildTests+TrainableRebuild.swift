// PhysicalRemovalRebuildTests: trainable rebuild tests. The suite and its traits are declared in PhysicalRemovalRebuildTests.swift.
// Past 150 lines: the trainable-slot rebuild and its teardown order, three tests.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKitTestSupport
@_spi(EstateMaintenance) import CorpusKit

extension PhysicalRemovalRebuildTests {
    // MARK: - Trainable slot
    /// Clause (e). The trainable slot is retrained in a shadow generation that the
    /// rebuild publishes, which leaves the previous serving generation as
    /// pending-reclaim. The new serving generation holds rows only for active IDs, and
    /// the removed record holds no trainable row in any generation: the rebuild deletes
    /// its rows from the superseded generation as well as from the serving one.
    @Test("trainable rebuild publishes and serves only active content")
    func trainableRebuildPublishesAndServesOnlyActiveContent() async throws {
        let fixture = try await Self.indexedFixture(
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        let store = await fixture.engine.sharedVectorStore
        let servingBefore = try await store.servingGeneration(for: Self.trainableModelID)

        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        try #require(
            rowsBefore.contains { $0.modelID == Self.trainableModelID && $0.generation == servingBefore },
            "precondition: the removed record has a serving-generation trainable row before the rebuild")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        // The rebuild publishes its shadow generation, so the serving generation advances.
        let servingAfter = try await store.servingGeneration(for: Self.trainableModelID)
        #expect(servingAfter > servingBefore,
                "the rebuild did not publish: serving generation stayed at \(servingBefore)")

        // The serving generation holds rows for exactly the active IDs.
        let servingRows = try await Self.vectorRows(fixture.storage, where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(Self.trainableModelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(servingAfter)),
        ]))
        let servingItems = Set(servingRows.map(\.itemID))
        #expect(servingItems == [Self.keptID, Self.otherKeptID],
                "serving generation holds rows for \(servingItems), expected the active IDs")

        // No trainable row for the removed record in any generation, the superseded one included.
        let removedRows = try await Self.rowsOf(Self.removedID, fixture.storage)
        let removedTrainable = removedRows.filter { $0.modelID == Self.trainableModelID }
        #expect(removedTrainable.isEmpty,
                "trainable rows for physically removed \(Self.removedID) remain: \(removedTrainable)")

        let hits = try await fixture.engine.recall(Self.removedText, limit: 10, now: Self.now).map(\.id)
        #expect(!hits.contains(Self.removedID),
                "recall returns physically removed \(Self.removedID) after a trainable rebuild")
    }

    /// Clause (f), CORPUSKIT_SPEC B-30. An interrupted reindex left a building shadow for
    /// the Random Indexing model, and that shadow already holds a row for the removed
    /// record. The rebuild resumes the shadow rather than abandoning it: it empties the
    /// shadow, rewrites the survivors into it, and publishes it. The serving generation
    /// becomes that shadow, no building shadow remains, and the removed record's row in
    /// the shadow does not survive.
    @Test("rebuild resumes an owned trainable shadow and publishes it without the removed record")
    func rebuildResumesOwnedTrainableShadowWithoutRemovedContent() async throws {
        let fixture = try await Self.indexedFixture(models: Self.mixedModels())
        let store = await fixture.engine.sharedVectorStore
        let servingBefore = try await store.servingGeneration(for: Self.trainableModelID)

        // Open a building shadow for the trainable model, as an interrupted reindex would
        // leave it, then write the removed record into it. While a shadow is building,
        // `addPayload` routes the row into that shadow generation.
        let begun = try await store.beginShadowGeneration(modelIDs: [Self.trainableModelID])
        let shadowGen = try #require(begun[Self.trainableModelID],
                                     "precondition: a building shadow is open for the trainable model")
        #expect(shadowGen > servingBefore,
                "shadow generation \(shadowGen) does not follow the serving generation \(servingBefore)")
        try await store.addPayload(
            itemID: Self.removedID, vectorIndex: 0,
            payload: VectorPayload(floats: [Float](repeating: 0.5, count: RandomIndexingProvider().dimensions)),
            modelID: Self.trainableModelID, modelVersion: Self.trainableModelVersion, filedAt: Self.now)
        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        try #require(
            rowsBefore.contains { $0.modelID == Self.trainableModelID && $0.generation == shadowGen },
            "precondition: the removed record has a row in the building shadow")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        // The rebuild resumed and published the shadow: it is the serving generation now,
        // and no building shadow is left for the trainable model.
        let servingAfter = try await store.servingGeneration(for: Self.trainableModelID)
        #expect(servingAfter == shadowGen,
                "the rebuild published generation \(servingAfter), expected the resumed shadow \(shadowGen)")
        let building = try await store.buildingShadowGenerations()
        #expect(building[Self.trainableModelID] == nil,
                "a building shadow remains for the trainable model: \(building)")

        let servingRows = try await Self.vectorRows(fixture.storage, where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(Self.trainableModelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(servingAfter)),
        ]))
        let servingItems = Set(servingRows.map(\.itemID))
        #expect(servingItems == [Self.keptID, Self.otherKeptID],
                "serving generation holds rows for \(servingItems), expected the active IDs")

        // The resumed shadow was emptied before the rewrite, so no row of the removed record
        // remains in it.
        let rowsAfter = try await Self.rowsOf(Self.removedID, fixture.storage)
        #expect(!rowsAfter.contains { $0.modelID == Self.trainableModelID && $0.generation == shadowGen },
                "the removed record's row survived in the resumed shadow generation \(shadowGen)")

        // Any generation of either model: the removed record must have no row left, including
        // the generation that served before the rebuild.
        let stale = rowsAfter.filter { $0.modelID == Self.statelessModelID || $0.modelID == Self.trainableModelID }
        #expect(stale.isEmpty,
                "vector rows remain for physically removed \(Self.removedID) in some generation: \(stale)")
    }

    // MARK: - Teardown order
    /// A rebuild that fails between its persisted-state deletes must never leave a
    /// trained basis without the counts it was trained from. The rebuild deletes bases
    /// before counts, as every other teardown in the kit does, so a failed basis delete
    /// leaves both in place. The fault is armed only after the fixture's reindex,
    /// because a train rollback deletes basis rows during setup.
    @Test("a failed basis delete during the rebuild leaves every basis with its counts")
    func failedBasisDeleteLeavesEveryBasisWithItsCounts() async throws {
        let inner = try makeScratchStorage()
        let fault = BasisDeleteFault()
        let fixture = try await Self.indexedFixture(
            models: Self.mixedModels(), storage: BasisDeleteFaultStorage(inner: inner, fault: fault))

        let basisBefore = try await modelKeys("corpus_provider_basis", inner)
        try #require(!basisBefore.isEmpty, "precondition: the fixture persisted a trained basis")
        let countsBefore = try await modelKeys("corpus_provider_counts", inner)
        try #require(basisBefore.isSubset(of: countsBefore),
                     "precondition: every basis has its counts before the rebuild")

        await fixture.source.drop(Self.removedID)
        fault.arm()
        await #expect(throws: BasisDeleteInjectedFault.self) {
            _ = try await fixture.engine.rebuildAfterPhysicalRemoval(now: Self.now)
        }

        let basisAfter = try await modelKeys("corpus_provider_basis", inner)
        let countsAfter = try await modelKeys("corpus_provider_counts", inner)
        try #require(!basisAfter.isEmpty, "the failed basis delete removed the basis rows anyway")
        let orphaned = basisAfter.subtracting(countsAfter)
        #expect(orphaned.isEmpty, "basis rows survive without their counts: \(orphaned)")
    }
}

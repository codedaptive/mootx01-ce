// PhysicalRemovalRebuildTests: mixed rebuild tests. The suite and its traits are declared in PhysicalRemovalRebuildTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKitTestSupport
@_spi(EstateMaintenance) import CorpusKit

extension PhysicalRemovalRebuildTests {
    // MARK: - Mixed slots (stateless and trainable together)
    /// Clause (a) for both slots at once. The deterministic slot and the Random Indexing
    /// slot each write the removed record's rows to the serving generation before the
    /// rebuild. The rebuild must leave no row for the removed record under either model
    /// in any generation. The survivors keep their rows under both slots and stay
    /// recallable by their own text; recall does not return the removed record.
    @Test("mixed rebuild leaves no vector row for physically removed content in any generation")
    func mixedRebuildLeavesNoVectorRowForRemovedContentInAnyGeneration() async throws {
        let fixture = try await Self.indexedFixture(models: Self.mixedModels())
        let store = await fixture.engine.sharedVectorStore
        let servingBefore = try await store.servingGeneration(for: Self.trainableModelID)

        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        try #require(
            rowsBefore.contains { $0.modelID == Self.trainableModelID && $0.generation == servingBefore },
            "precondition: the removed record has a serving-generation trainable row before the rebuild")
        try #require(
            rowsBefore.contains { $0.modelID == Self.statelessModelID && $0.vectorIndex == 0 },
            "precondition: the removed record has a stateless lane-0 row before the rebuild")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        let rowsAfter = try await Self.rowsOf(Self.removedID, fixture.storage)
        let stale = rowsAfter.filter { $0.modelID == Self.statelessModelID || $0.modelID == Self.trainableModelID }
        #expect(stale.isEmpty,
                "vector rows remain for physically removed \(Self.removedID) in some generation: \(stale)")

        let servingAfter = try await store.servingGeneration(for: Self.trainableModelID)
        let trainableServing = try await Self.vectorRows(fixture.storage, where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(Self.trainableModelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(servingAfter)),
        ]))
        let statelessRows = try await Self.vectorRows(fixture.storage, where: .eq(
            Column(table: "vectors", name: "model_id"), .text(Self.statelessModelID)))
        for id in [Self.keptID, Self.otherKeptID] {
            #expect(trainableServing.contains { $0.itemID == id },
                    "the trainable serving generation holds no row for surviving \(id)")
            #expect(statelessRows.contains { $0.itemID == id && $0.vectorIndex == 0 },
                    "the stateless lane-0 row is missing for surviving \(id)")
        }

        let removedHits = try await fixture.engine.recall(Self.removedText, limit: 10, now: Self.now).map(\.id)
        #expect(!removedHits.contains(Self.removedID),
                "recall returns physically removed \(Self.removedID) after the rebuild")
        for survivor in [(id: Self.keptID, text: Self.keptText), (id: Self.otherKeptID, text: Self.otherKeptText)] {
            let hits = try await fixture.engine.recall(survivor.text, limit: 10, now: Self.now).map(\.id)
            #expect(hits.contains(survivor.id), "survivor \(survivor.id) is not recalled by its own text")
        }
    }

    /// Clause (a) for a superseded trainable generation. A second reindex before the
    /// removal publishes a new Random Indexing generation and leaves the first as
    /// pending-reclaim, so that first generation holds the removed record's rows when
    /// the rebuild runs. The rebuild must clear those rows too, not only the serving
    /// generation's.
    @Test("mixed rebuild clears removed content from a superseded trainable generation")
    func mixedRebuildClearsSupersededTrainableGeneration() async throws {
        let fixture = try await Self.indexedFixture(models: Self.mixedModels())
        let store = await fixture.engine.sharedVectorStore

        try await fixture.engine.reindex(now: Self.now)
        let servingBefore = try await store.servingGeneration(for: Self.trainableModelID)
        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        try #require(
            rowsBefore.contains { $0.modelID == Self.trainableModelID && $0.generation != servingBefore },
            "precondition: a superseded trainable generation holds rows for the removed record")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        let rowsAfter = try await Self.rowsOf(Self.removedID, fixture.storage)
        let stale = rowsAfter.filter { $0.modelID == Self.statelessModelID || $0.modelID == Self.trainableModelID }
        #expect(stale.isEmpty,
                "vector rows remain for physically removed \(Self.removedID) in some generation: \(stale)")
    }

    /// Claim-skip guard. Another consumer claims the deterministic family in both
    /// claimed lanes, so that family is shared. The engine does not delete rows in a
    /// shared family, so the removed record's stateless rows in both lanes survive the
    /// rebuild. Only the stateless rows are asserted here; the trainable rows are the
    /// subject of the tests above and of `PhysicalRemovalRebuildTests+TrainableRebuild.swift`.
    @Test("rebuild keeps stateless rows of a representation family another consumer claims")
    func rebuildKeepsStatelessRowsOfSharedFamily() async throws {
        let fixture = try await Self.indexedFixture(models: Self.mixedModels())
        let claims = VectorRepresentationClaims(storage: fixture.storage)
        for lane in Self.claimedLanes {
            try await claims.registerClaim(
                consumer: Self.foreignConsumer,
                key: VectorRepresentationKey(
                    modelID: Self.statelessModelID, modelVersion: Self.statelessModelVersion,
                    vectorIndex: Int(lane)),
                now: Self.now)
        }

        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        for lane in Self.claimedLanes {
            try #require(
                rowsBefore.contains { $0.modelID == Self.statelessModelID && $0.vectorIndex == lane },
                "precondition: the removed record has a stateless lane-\(lane) row before the rebuild")
        }

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        let rowsAfter = try await Self.rowsOf(Self.removedID, fixture.storage)
        for lane in Self.claimedLanes {
            #expect(rowsAfter.contains { $0.modelID == Self.statelessModelID && $0.vectorIndex == lane },
                    "claimed stateless lane-\(lane) row for physically removed \(Self.removedID) was deleted")
        }
    }
}

// ShadowReclaimGuardProviderTests: estate reclaim tests. The suite and its traits are declared in ShadowReclaimGuardProviderTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowReclaimGuardProviderTests {
    /// SPEC B-30: a failed basis metadata read abandons the found orphan; Rust twin T13.
    @Test func t13EstateReclaimReadFailureAbandonsTheLsaV1Orphan() async throws {
        let estate = ShadowGuardEstate(name: "reclaim-read-fault")
        let model = "lsa-v1"
        let orphan = try await stageEstateLSAOrphan(estate, model: model)
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let cell = FaultCell(table: "corpus_provider_basis_meta")
        let faulting = FaultingStorage(wrapping: storage, cell: cell)
        let vectors = VectorStore(storage: faulting)
        #expect(try await vectors.buildingShadowGenerations()[model] == orphan)
        cell.arm(.backendUnavailable(reason: "basis metadata read fault"))
        await #expect(throws: StorageError.backendUnavailable(reason: "basis metadata read fault")) {
            try await ScopedLSAIndex(storage: faulting, vectorStore: vectors).reclaimEstateLSA()
        }
        #expect(try await vectors.buildingShadowGenerations()[model] == nil)
        await storage.close()
    }

    // MARK: T8
    /// The estate reclaim owns `lsa-v1`. It ends the orphan it finds by publishing that
    /// orphan's generation, and it keeps the lsa-v1 registry row, which records the
    /// highest number issued. The published generation is read from the store that
    /// published it, which keeps the value it set in its serving cache.
    @Test("T8 reclaimEstateLSA ends the lsa-v1 orphan and publishes its generation")
    func t8ReclaimEndsEstateOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t8")
        let model = "lsa-v1"
        let orphan = try await stageEstateLSAOrphan(estate, model: model)

        // Process 2: reopen and run the estate reclaim with a store that has no cache.
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the lsa-v1 orphan survives the reopen; building = \(listed)")

        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: the estate reclaim ends the lsa-v1 building shadow; building = \(building)")

        let published = try await vectors.servingGeneration(for: model)
        #expect(published == orphan,
                "B-30: the reclaim publishes the orphan's G=\(orphan), not a new generation; published generation is \(published)")
        #expect(try await BasisStore(storage: storage).trainedChunkCount(modelID: model, modelVersion: "1.1.0") == nil,
                "the reclaim clears the lsa-v1 basis metadata row")
        await storage.close()
    }

    /// T20: an interrupted reclaim must not leave metadata without basis parts; Rust twin T20.
    @Test("T20 estate reclaim preserves basis parts when metadata deletion fails")
    func t20EstateReclaimMetaDeleteFailurePreservesBasis() async throws {
        let estate = ShadowGuardEstate(name: "t20")
        let model = "lsa-v1"
        _ = try await stageEstateLSAOrphan(estate, model: model)
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let metaTable = "corpus_provider_basis_meta"
        let basisTable = "corpus_provider_basis"
        let metaPredicate = StoragePredicate.eq(Column(table: metaTable, name: "model_id"), .text(model))
        let basisPredicate = StoragePredicate.eq(Column(table: basisTable, name: "model_id"), .text(model))
        try #require(try await storage.rowStore.count(table: metaTable, where: metaPredicate) > 0)
        try #require(try await storage.rowStore.count(table: basisTable, where: basisPredicate) > 0)

        let cell = FaultCell(table: metaTable)
        let faulting = DeleteFaultStorage(base: storage, cell: cell)
        cell.arm(.backendUnavailable(reason: "metadata delete fault"))
        await #expect(throws: StorageError.backendUnavailable(reason: "metadata delete fault")) {
            try await ScopedLSAIndex(storage: faulting, vectorStore: VectorStore(storage: storage)).reclaimEstateLSA()
        }
        let metaRows = try await storage.rowStore.count(table: metaTable, where: metaPredicate)
        let basisRows = try await storage.rowStore.count(table: basisTable, where: basisPredicate)
        #expect(!(metaRows > 0 && basisRows == 0), "metadata must not survive without basis parts")
        await storage.close()
    }

    // MARK: T9
    /// Process 2 resumes the wing's orphan, then the recheck before publish throws. The
    /// owner's catch must end the resumed shadow. Without that abandon the shadow stays
    /// listed building for the wing's model.
    @Test("T9 buildWingLSA throws at the pre-publish recheck after resuming: no building shadow remains")
    func t9WingBuildThrowAfterResumeLeavesNoBuildingShadow() async throws {
        let estate = ShadowGuardEstate(name: "t9")
        let wingID = UUID().uuidString
        let model = try ScopedLSAIndex.modelID(wingID: wingID)
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the wing orphan survives the reopen; building = \(listed)")

        let script = RecheckScript(failingCall: 3)
        let index = ScopedLSAIndex(storage: storage, vectorStore: vectors)
        await #expect(throws: RecheckFailure.self) {
            try await index.buildWingLSA(
                ScopedBuildRequest(wingID: wingID, membershipRevision: "wing-rev-1",
                                   maxDocuments: 100, now: Self.providerNow),
                cohort: Self.wingDocuments,
                stillCurrent: { try await script.next() })
        }

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a wing build that throws after resuming abandons the shadow it resumed; building = \(building)")
        await storage.close()
    }

    // MARK: T10
    /// Process 2 resumes the room's orphan, then the recheck before publish throws. The
    /// owner's catch must end the resumed shadow. Without that abandon the shadow stays
    /// listed building for the room's model.
    @Test("T10 RoomTopicStore.build throws at the pre-publish recheck after resuming: no building shadow remains")
    func t10RoomBuildThrowAfterResumeLeavesNoBuildingShadow() async throws {
        let estate = ShadowGuardEstate(name: "t10")
        let roomID = UUID().uuidString
        let model = try RoomTopicStore.modelID(roomID: roomID)
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the room orphan survives the reopen; building = \(listed)")

        let script = RecheckScript(failingCall: 3)
        let store = RoomTopicStore(storage: storage, vectorStore: vectors)
        await #expect(throws: RecheckFailure.self) {
            try await store.build(
                roomID: roomID, membershipRevision: "room-rev-1", cohort: Self.roomDocuments,
                options: Self.roomOptions, now: Self.providerNow,
                stillCurrent: { try await script.next() })
        }

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a room build that throws after resuming abandons the shadow it resumed; building = \(building)")
        await storage.close()
    }

    // MARK: T14
    /// An estate with no lsa-v1 building shadow, provider row or vector row has nothing
    /// to reclaim: the reclaim returns, begins no shadow and writes no registry row.
    @Test("T14 reclaimEstateLSA with nothing to reclaim begins no shadow and writes no registry row")
    func t14EstateReclaimWithNothingToReclaimBeginsNoShadow() async throws {
        let estate = ShadowGuardEstate(name: "t14")
        let model = "lsa-v1"
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)

        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()

        let building = try await shadowGuardBuilding(storage)
        #expect(building[model] == nil,
                "B-30: a reclaim with nothing to do begins no lsa-v1 shadow; building = \(building)")
        let registry = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)),
            orderBy: [], limit: nil, offset: nil)
        #expect(registry.isEmpty,
                "a reclaim with nothing to do writes no lsa-v1 registry row; rows = \(registry.map(\.values))")
        await storage.close()
    }
}

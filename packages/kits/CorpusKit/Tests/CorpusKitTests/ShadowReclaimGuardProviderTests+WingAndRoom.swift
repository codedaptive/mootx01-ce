// ShadowReclaimGuardProviderTests: wing and room tests. The suite and its traits are declared in ShadowReclaimGuardProviderTests.swift.
// Past 150 lines: the wing and room orphan cases T4 to T7 and the changed room cohort, one test per case.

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
    // MARK: T4
    /// A completed wing build resumes the wing's orphan: it publishes G and replaces the
    /// stale reference row under <model>@G with the cohort's own references.
    @Test("T4 buildWingLSA resumes the orphan: serving becomes G, and the stale reference is replaced by the cohort")
    func t4WingBuildResumesOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t4")
        let wingID = UUID().uuidString
        let model = try ScopedLSAIndex.modelID(wingID: wingID)
        let orphan = try await stageOrphan(estate, model: model, staleReferenceID: "ghost-doc")

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the wing orphan survives the reopen; building = \(listed)")

        let index = ScopedLSAIndex(storage: storage, vectorStore: vectors)
        let report = try await index.buildWingLSA(
            ScopedBuildRequest(wingID: wingID, membershipRevision: "wing-rev-1",
                               maxDocuments: 100, now: Self.providerNow),
            cohort: Self.wingDocuments,
            stillCurrent: { true })
        #expect(report.completed,
                "precondition: the cohort is within budget and complete; reason \(report.reason ?? "nil")")

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a completed wing build ends its building shadow; building = \(building)")

        let serving = try await shadowGuardServing(storage, modelID: model)
        #expect(serving == orphan,
                "B-30: the resumed wing build publishes G=\(orphan); serving generation is \(serving)")

        let references = try await CorpusProviderCountsStore(storage: storage)
            .references(modelID: "\(model)@\(orphan)", modelVersion: "1.1.0")
        #expect(Set(references.map(\.contentID)) == Set(Self.wingDocuments.map(\.id)),
                "B-30: references under \(model)@\(orphan) are exactly the cohort; got \(references.map(\.contentID).sorted())")
        await storage.close()
    }

    // MARK: T5
    /// A wing build refused on the work budget starts no shadow of its own. The owner
    /// must still end the orphan it found, and serving stays at its published value.
    @Test("T5 a budget-refused wing build abandons the orphan and leaves serving unchanged")
    func t5RefusedWingBuildAbandonsOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t5")
        let wingID = UUID().uuidString
        let model = try ScopedLSAIndex.modelID(wingID: wingID)
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the wing orphan survives the reopen; building = \(listed)")
        let servingBefore = try await shadowGuardServing(storage, modelID: model)

        let index = ScopedLSAIndex(storage: storage, vectorStore: vectors)
        let report = try await index.buildWingLSA(
            ScopedBuildRequest(wingID: wingID, membershipRevision: "wing-rev-1",
                               maxDocuments: 2, now: Self.providerNow),
            cohort: Self.wingDocuments,
            stillCurrent: { true })
        #expect(!report.completed && report.reason == "work_budget",
                "precondition: a two-document budget refuses the five-document cohort; reason \(report.reason ?? "nil")")

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a refused wing build abandons the orphan it found; building = \(building)")

        let servingAfter = try await shadowGuardServing(storage, modelID: model)
        #expect(servingAfter == servingBefore,
                "B-30: an unfinished owner leaves serving at \(servingBefore); got \(servingAfter)")
        await storage.close()
    }

    // MARK: T6
    /// A completed room build resumes the room's orphan: it publishes G, not G + 1.
    @Test("T6 RoomTopicStore.build resumes the orphan: serving becomes G and nothing is left building")
    func t6RoomBuildResumesOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t6")
        let roomID = UUID().uuidString
        let model = try RoomTopicStore.modelID(roomID: roomID)
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the room orphan survives the reopen; building = \(listed)")

        let store = RoomTopicStore(storage: storage, vectorStore: vectors)
        let report = try await store.build(
            roomID: roomID, membershipRevision: "room-rev-1", cohort: Self.roomDocuments,
            options: Self.roomOptions, now: Self.providerNow,
            stillCurrent: { true })
        #expect(report.completed,
                "precondition: the four-member cohort meets the floor and completes; reason \(report.reason ?? "nil")")

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a completed room build ends its building shadow; building = \(building)")

        let serving = try await shadowGuardServing(storage, modelID: model)
        #expect(serving == orphan,
                "B-30: the resumed room build publishes G=\(orphan); serving generation is \(serving)")
        await storage.close()
    }

    // MARK: T7
    /// A room build under the source floor returns before it touches any shadow. The
    /// owner must still end the orphan it found, and serving stays at its published value.
    @Test("T7 a room build under the source floor abandons the orphan and leaves serving unchanged")
    func t7UnderFloorRoomBuildAbandonsOrphan() async throws {
        let estate = ShadowGuardEstate(name: "t7")
        let roomID = UUID().uuidString
        let model = try RoomTopicStore.modelID(roomID: roomID)
        let orphan = try await stageOrphan(estate, model: model)

        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let listed = try await vectors.buildingShadowGenerations()
        #expect(listed[model] == orphan, "precondition: the room orphan survives the reopen; building = \(listed)")
        let servingBefore = try await shadowGuardServing(storage, modelID: model)

        let store = RoomTopicStore(storage: storage, vectorStore: vectors)
        let report = try await store.build(
            roomID: roomID, membershipRevision: "room-rev-1",
            cohort: Array(Self.roomDocuments.prefix(2)),
            options: Self.roomOptions, now: Self.providerNow,
            stillCurrent: { true })
        #expect(!report.completed && report.reason == "work_budget_or_floor",
                "precondition: two members is below the minimum of three; reason \(report.reason ?? "nil")")

        let building = try await vectors.buildingShadowGenerations()
        #expect(building[model] == nil,
                "B-30: a room build that returns early abandons the orphan it found; building = \(building)")

        let servingAfter = try await shadowGuardServing(storage, modelID: model)
        #expect(servingAfter == servingBefore,
                "B-30: an unfinished owner leaves serving at \(servingBefore); got \(servingAfter)")
        await storage.close()
    }

    /// SPEC B-30; twin: shadow_reclaim_guard_room_topic_tests/early_return_abandon.rs T7, changed cohort.
    @Test func changedRoomCohortAbandonsOrphan() async throws {
        let estate = ShadowGuardEstate(name: "room-changed")
        let roomID = UUID().uuidString
        let model = try RoomTopicStore.modelID(roomID: roomID)
        let orphan = try await stageOrphan(estate, model: model)
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        #expect(try await vectors.buildingShadowGenerations()[model] == orphan)
        let serving = try await shadowGuardServing(storage, modelID: model)
        let report = try await RoomTopicStore(storage: storage, vectorStore: vectors).build(
            roomID: roomID, membershipRevision: "room-rev-1", cohort: Self.roomDocuments,
            options: Self.roomOptions, now: Self.providerNow, stillCurrent: { false })
        #expect(!report.completed)
        #expect(report.reason == "changed_or_cancelled")
        #expect(try await vectors.buildingShadowGenerations()[model] == nil)
        #expect(try await shadowGuardServing(storage, modelID: model) == serving)
        await storage.close()
    }
}

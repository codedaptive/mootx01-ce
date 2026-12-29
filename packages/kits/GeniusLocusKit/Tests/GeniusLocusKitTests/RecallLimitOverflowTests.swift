import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitWholeRecordDense
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Recall limit overflow")
struct RecallLimitOverflowTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let bodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is staging. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to April. Falcon deploy target is production. Lee owns the Falcon rollout checklist."
    ]

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "recall-limit-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        return (kit, handle, storage)
    }

    private func fixture() async throws -> (GeniusLocusKit, EstateHandle, [String]) {
        let (kit, handle, storage) = try await openEstate()
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: FirstWordAxisProvider(modelID: "limit-float"))])
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        var ids: [String] = []
        for body in bodies {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: body, channel: .typed, room: "limit-tests", latticeAnchor: .udc("000"),
                addedBy: "limit-tests", embeddingModelID: "limit-test"), mode: .impatient, now: now)
            ids.append(drawer.id)
            _ = try await storage.rowStore.update(
                table: "drawers",
                values: ["adjectiveBitmap": .bitmap(0),
                         "operationalBitmap": .bitmap(drawer.operationalBitmap | DrawerFeatureFlags.isVague.rawValue)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            try await corpus.indexContent(id: drawer.id, now: now)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectors, for: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        return (kit, handle, ids)
    }

    @Test func recallAtIntMaxLimitReturnsEveryHit() async throws {
        let (kit, handle, ids) = try await fixture()
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: .byEventTimeDesc),
            mode: .locusOnly, scoring: .raw, limit: .max, fallback: .failClosed, origin: .internal)
        let result = try await kit.recall(handle, request, now: now)
        #expect(result.hits.count == 2)
        #expect(Set(result.hits.map(\.id)) == Set(ids))
    }

    @Test func unionBestRecallAtIntMaxLimitReturnsEveryHit() async throws {
        let (kit, handle, ids) = try await fixture()
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: .max, fallback: .failClosed,
            queryText: "Project Falcon rollout checklist", origin: .internal)
        let result = try await kit.recall(handle, request, now: now)
        #expect(result.hits.count == 2)
        #expect(Set(result.hits.map(\.id)) == Set(ids))
    }

    @Test func vagueRecallAtIntMaxLimitReturnsEveryHit() async throws {
        let (kit, handle, ids) = try await fixture()
        let result = try await kit.vagueRecall(handle, query: "Project Falcon rollout checklist", hitLimit: .max, now: now)
        #expect(result.vagueHits.count == 2)
        #expect(Set(result.vagueHits.map(\.id)) == Set(ids))
    }

    @Test func similarRecallAtIntMaxLimitReturnsEveryHit() async throws {
        let (kit, handle, ids) = try await fixture()
        let hits = try await kit.similarRecall(handle, query: "Project Falcon rollout checklist", limit: .max, filter: .unconfirmed)
        #expect(hits.count == 2)
        #expect(Set(hits.map(\.id)) == Set(ids))
    }

    @Test func querySignalRejectsIntMaxLimit() async throws {
        let (kit, handle, _) = try await openEstate()
        let request = SignalReadRequest(query: "Falcon", signal: .init(kind: .dense, model: "limit-float"),
                                        mode: "only", limit: .max)
        await #expect(throws: SignalReadError.invalidLimit(Int.max)) {
            try await kit.querySignal(handle, request)
        }
    }

    @Test func querySignalRejectsIntMaxBudget() async throws {
        let (kit, handle, _) = try await openEstate()
        let request = SignalReadRequest(query: "Falcon", signal: .init(kind: .dense, model: "limit-float"),
                                        mode: "only", limit: 1, budget: .max)
        await #expect(throws: SignalReadError.invalidBudget(Int.max)) {
            try await kit.querySignal(handle, request)
        }
    }
}

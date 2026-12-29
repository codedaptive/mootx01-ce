import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import CorpusKit

private actor EncodedBatches {
    var batches: [[String]] = []
    func append(_ ids: [String]) { batches.append(ids) }
}

@Suite struct ContentDrainClaimLimitTests {
    @Test func defaultClaimLimitIsTheProductionValue() {
        #expect(CorpusContentEngine.contentDrainClaimLimit == 2048)
        #expect(CorpusContentEngine.contentDrainClaimLimitInForce == 2048)
        #expect(CorpusContentEngine.contentDrainClaimLimitForTests == nil)
    }

    @Test func aScopedClaimLimitBoundsEachClaimOfTheMountedWorker() async throws {
        try await CorpusContentEngine.$contentDrainClaimLimitForTests.withValue(3) {
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await migrateStandaloneProfile(storage)
            let store = CorpusDocumentStore(storage: storage)
            let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
            var items: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
            for id in ["one", "two", "three", "four", "five", "six", "seven"] {
                let record = try await store.put("fixture text \(id)", id: id, now: now)
                items.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
            }
            let engine = try await CorpusContentEngine(
                storage: storage,
                configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
                source: store)
            let observed = EncodedBatches()
            await engine.setOnEncoded { ids, _, _ in await observed.append(ids) }
            try await engine.mountIngestQueue()
            try await engine.enqueueChangeBatch(items)
            try await engine.awaitIngestDrain()
            await engine.dropIngestQueue()

            let batches = await observed.batches
            #expect(batches.allSatisfy { $0.count <= 3 })
            #expect(batches.map(\.count).max() == 3)
            #expect(Set(batches.flatMap { $0 }) == Set(["one", "two", "three", "four", "five", "six", "seven"]))
        }
    }
}

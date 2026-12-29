import Foundation
import CorpusKitProviders
import CorpusKitTestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit

func makeDrainSettleFixture(gate: DrainClaimGateStandIn, now: Date, busyTimeout: TimeInterval? = nil) async throws
    -> (SQLiteStorage, CorpusContentEngine, CorpusDocumentStore) {
    let storage: SQLiteStorage
    if let busyTimeout {
        let url = TestScratch.directory.appendingPathComponent("drain-settle-\(UUID().uuidString).sqlite3")
        storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: busyTimeout)))
    } else {
        storage = try makeScratchStorage()
    }
    try await migrateStandaloneProfile(storage)
    let documents = CorpusDocumentStore(storage: storage)
    let engine = try await CorpusContentEngine(
        storage: storage,
        configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
        source: documents, models: [.randomIndexing(provider: RandomIndexingProvider())], claimGate: gate)
    for (id, text) in [("a", "harbour ferry lantern tide anchor vessel quay water"),
                       ("b", "copper forest mountain trail river valley meadow sky"),
                       ("c", "harbour ferry sail wind vessel ocean shore")] {
        try await documents.put(text, id: id, now: now)
    }
    try await engine.reindex(now: now)
    return (storage, engine, documents)
}

func waitForTrainedChunkCount(
    _ expected: Int, in basis: BasisStore, after commits: AsyncStream<TableChange>
) async throws -> Bool {
    try await withThrowingTaskGroup(of: Bool.self) { group in
        defer { group.cancelAll() }
        group.addTask {
            for await _ in commits {
                if try await basis.trainedChunkCount(modelID: "random-indexing-v1", modelVersion: "1.1.0") == expected {
                    return true
                }
            }
            return false
        }
        group.addTask {
            try await Task.sleep(for: .seconds(30))
            return false
        }
        return try await group.next() == true
    }
}

func enqueueDrainSettleGrowth(
    _ engine: CorpusContentEngine, _ documents: CorpusDocumentStore, now: Date
) async throws {
    var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
    for id in ["d", "e", "f"] {
        let record = try await documents.put("silver orchard blossom garden \(id)", id: id, now: now)
        changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
    }
    try await engine.enqueueChangeBatch(changes)
}

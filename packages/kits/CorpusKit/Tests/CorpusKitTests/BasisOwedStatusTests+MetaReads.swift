import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import CorpusKit

extension BasisOwedStatusTests {
    private func countedMemoryStorage() -> (any Storage, ReadCounters) {
        let counters = ReadCounters()
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        return (CountingStorage(inner: inner, counters: counters), counters)
    }

    @Test func trainedChunkCountReadsTheMetaRowAlone() async throws {
        let (storage, counters) = countedMemoryStorage()
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        func keyAndMetadata(_ model: String, _ trained: Int64) -> [String: TypedValue] {
            ["model_id": .text(model), "model_version": .text("1"),
             "trained_at": .timestamp(Date(timeIntervalSince1970: 1_750_000_000)),
             "trained_chunk_count": .int(trained)]
        }
        for model in ["both", "part-only"] {
            var part = keyAndMetadata(model, 99)
            part["part_index"] = .int(0)
            part["basis"] = .blob(Data([1, 2, 3]))
            _ = try await storage.rowStore.insert(table: "corpus_provider_basis", values: part)
        }
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_basis_meta", values: keyAndMetadata("both", 7))

        let store = BasisStore(storage: storage)
        let cases: [(String, String, Int?)] = [
            ("both", "1", 7), ("both", "2", nil), ("part-only", "1", nil), ("absent", "1", nil)
        ]
        for (model, version, expected) in cases {
            #expect(try await store.trainedChunkCount(modelID: model, modelVersion: version) == expected,
                    "\(model) \(version)")
        }
        #expect(counters.basisReads == 0)
    }

    @Test func settleCountReadTouchesNoBasisRow() async throws {
        let (storage, counters) = countedMemoryStorage()
        let source = MapSource()
        await seed(source, 3)
        let engine = try await makeEngine(storage, source)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await engine.reindex(now: now)

        counters.reset()
        #expect(try await engine.indexContent(id: "owed-000", now: now.addingTimeInterval(1)))
        #expect(counters.basisMetaReads > 0, "the settle read the trained count")
        #expect(counters.basisReads == 0)
    }

    @Test func retiredProviderLosesItsMetaRow() async throws {
        let (storage, _) = countedMemoryStorage()
        let engine = try await makeEngine(storage, MapSource(), models: [.deterministic])
        let store = BasisStore(storage: storage)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.upsert(PersistedBasis(
            modelID: Self.riModelID, modelVersion: "1.1.0", basis: Data([1, 2, 3]),
            trainedAt: now, trainedChunkCount: 5))
        try #require(try await store.trainedChunkCount(modelID: Self.riModelID, modelVersion: "1.1.0") == 5)

        try await engine.reconcileConfiguredProviders(now: now)

        #expect(try await store.trainedChunkCount(modelID: Self.riModelID, modelVersion: "1.1.0") == nil)
    }
}

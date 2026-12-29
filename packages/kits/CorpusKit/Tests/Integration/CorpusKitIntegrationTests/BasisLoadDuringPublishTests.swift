import CorpusKit
import CorpusKitTestSupport
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import Testing

@Suite(.scratchDirectory)
struct BasisLoadDuringPublishTests {
    @Test func loadDuringPublishReturnsAWholeBasis() async throws {
        let url = TestScratch.directory.appendingPathComponent("basis-publish-\(UUID().uuidString).sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        let store = BasisStore(storage: storage, chunkByteLimit: 16)
        let old = PersistedBasis(modelID: "model", modelVersion: "1", basis: Data(repeating: 1, count: 50),
                                 trainedAt: Date(timeIntervalSince1970: 1_750_000_000), trainedChunkCount: 5)
        let new = PersistedBasis(modelID: "model", modelVersion: "1", basis: Data(repeating: 2, count: 65),
                                 trainedAt: Date(timeIntervalSince1970: 1_750_000_060), trainedChunkCount: 8)
        try await store.upsert(old)
        let reader = try await storage.transaction(isolation: .serializable) { txn in
            let rows = txn.rowStore
            let predicate = StoragePredicate.and([
                .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(new.modelID)),
                .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(new.modelVersion))
            ])
            _ = try await rows.delete(table: "corpus_provider_basis", where: predicate)
            let metadata: [String: TypedValue] = [
                "model_id": .text(new.modelID), "model_version": .text(new.modelVersion),
                "trained_at": .timestamp(new.trainedAt), "trained_chunk_count": .int(Int64(new.trainedChunkCount))
            ]
            _ = try await rows.upsert(table: "corpus_provider_basis_meta", values: metadata,
                                      conflictColumns: ["model_id", "model_version"])
            let (events, signal) = AsyncStream<String>.makeStream()
            let reader = Task.detached {
                defer { _ = signal.yield("finished") }
                return try await store.load(modelID: "model", modelVersion: "1")
            }
            let gateMonitor = Task.detached {
                let clock = ContinuousClock()
                let deadline = clock.now.advanced(by: .seconds(30))
                while !Task.isCancelled {
                    if await storage.gateWaiterCount() > 0 {
                        _ = signal.yield("parked")
                        return
                    }
                    if clock.now >= deadline {
                        _ = signal.yield("deadline")
                        return
                    }
                    try? await Task.sleep(for: .milliseconds(5))
                }
            }
            var iterator = events.makeAsyncIterator()
            let event = await iterator.next()
            gateMonitor.cancel()
            #expect(event != "deadline", "Reader neither finished nor parked at the transaction gate within 30 seconds")
            for (index, start) in stride(from: 0, to: new.basis.count, by: 16).enumerated() {
                var part = metadata
                part["part_index"] = .int(Int64(index))
                part["basis"] = .blob(new.basis.subdata(in: start..<min(start + 16, new.basis.count)))
                _ = try await rows.insert(table: "corpus_provider_basis", values: part)
            }
            return reader
        }
        let loaded = try await reader.value
        #expect(loaded == old || loaded == new)
        await storage.close()
    }
}

import CorpusKit
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing

@Suite("CorpusSyncEngineState", .serialized, .scratchDirectory)
struct CorpusSyncEngineStateTests {
    /// The erasure check counts rows in every generation. A vector row for an erased id is planted in
    /// generation 0 and a shadow generation is published, so the row is superseded; the count still
    /// finds it.
    @Test func erasureCheckCatchesASupersededGenerationRowLeftForAnErasedID() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory.appendingPathComponent("corpus-erasure-generation-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            let receiver = try await twoSlotCorpus(base, trace: TrainingTrace())
            try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
            let covered = try await chunkIDs(base, source: sourceS)
            let id = try #require(covered.first)
            let sender = try await makeDevice("generation-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let seam = CorpusKitSync.inboundStorage(wrapping: base)
            for row in try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName) {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }
            try await receiver.reconcileErasureDerivedState()
            let model = "trace-ri-v1"
            try #require(try await heldRowCountEveryGeneration(base: base, ids: covered, model: model) == 0)
            let store = await receiver.sharedVectorStore
            try #require(try await store.servingGeneration(for: model) == 0)
            try await store.addVector(itemID: id.uuidString, engram: Engram(blocks: 1, 0, 0, 0),
                                      modelID: model, modelVersion: "1", filedAt: tIngest)
            _ = try await store.beginShadowGeneration(modelIDs: [model])
            try await store.publishShadowGeneration(modelIDs: [model])
            try #require(try await store.servingGeneration(for: model) == 1)
            let rows = try await base.rowStore.query(table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(id.uuidString)),
                .eq(Column(table: "vectors", name: "model_id"), .text(model)),
                .eq(Column(table: "vectors", name: "generation"), .int(0))
            ]), orderBy: [], limit: nil, offset: nil)
            try #require(rows.count == 1)
            #expect(try await heldRowCountEveryGeneration(base: base, ids: [id], model: model) == 1,
                    "the erasure check misses a superseded-generation row left for an erased id")
        }
    }
}

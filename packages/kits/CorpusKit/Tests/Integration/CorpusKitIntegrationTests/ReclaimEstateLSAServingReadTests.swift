import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import SynapseKit
import Testing

@Suite(.serialized, .scratchDirectory)
struct ReclaimEstateLSAServingReadTests {
    @Test(arguments: ["bad key", "bad payload", "valid"])
    func reclaimEstateLSAUsesDecodableServingVectors(_ testCase: String) async throws {
        let storage = try makeScratchStorage()
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        let vectors = await engine.sharedVectorStore
        try await vectors.addPayload(itemID: "legacy-doc", vectorIndex: 0,
            payload: VectorPayload(floats: [0.25, 0.5, 0.75]), modelID: "lsa-v1",
            modelVersion: "1.0.0", filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        let model = StoragePredicate.eq(Column(table: "vectors", name: "model_id"), .text("lsa-v1"))
        if testCase == "bad key" {
            #expect(try await storage.rowStore.update(table: "vectors", values: ["vector_index": .int(-1)], where: model) == 1)
        } else if testCase == "bad payload" {
            #expect(try await storage.rowStore.update(table: "vectors", values: ["kind": .int(99)], where: model) == 1)
        }
        let registryPredicate = StoragePredicate.eq(Column(table: "vector_generations", name: "model_id"), .text("lsa-v1"))
        let before = try await storage.rowStore.query(table: "vectors", where: model, orderBy: [], limit: nil, offset: nil)
        let registryBefore = try await storage.rowStore.query(table: "vector_generations", where: registryPredicate, orderBy: [], limit: nil, offset: nil)
        try #require(before.count == 1)
        try #require(registryBefore.isEmpty)
        try await ScopedLSAIndex(storage: storage, vectorStore: vectors).reclaimEstateLSA()
        let after = try await storage.rowStore.query(table: "vectors", where: model, orderBy: [], limit: nil, offset: nil)
        let registryAfter = try await storage.rowStore.query(table: "vector_generations", where: registryPredicate, orderBy: [], limit: nil, offset: nil)
        #expect(try await vectors.buildingShadowGenerations()["lsa-v1"] == nil)
        if testCase == "valid" {
            #expect(try await vectors.servingGeneration(for: "lsa-v1") == 1)
            #expect(!after.contains { $0["generation"] == .int(1) })
            #expect(registryAfter.count == 1)
        } else {
            #expect(after.map(\.values) == before.map(\.values))
            #expect(registryAfter.isEmpty)
        }
    }
}

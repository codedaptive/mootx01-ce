import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    @Test func shadowedInvalidFloatDuplicateRejectsWholeBatch() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        var withNaN = [Float](repeating: 0.5, count: 8)
        withNaN[0] = .nan
        let batch = [
            VectorPayloadInput(itemID: "versioned", vectorIndex: 1,
                               payload: VectorPayload(floats: withNaN),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
            VectorPayloadInput(itemID: "versioned", vectorIndex: 1,
                               payload: VectorPayload(floats: [Float](repeating: 1.0, count: 8)),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
        ]
        await #expect(performing: { try await store.addPayloads(batch) },
                      throws: isNonFiniteVectorError)

        let snap = await store.snapshotForTesting()
        #expect(liveVersionedKeys(snap).isEmpty,
                "a refused batch writes no binary slot at (versioned, 0, test-model)")
        #expect(try await store.vectors(forItemID: "versioned").isEmpty,
                "a refused batch writes no table row")
        #expect(try await store.getPayload(itemID: "versioned", vectorIndex: 1, modelID: "test-model") == nil,
                "a refused batch writes no float row at (versioned, 1, test-model)")
        let floatHits = try await store.findNearestFloat(
            probe: [Float](repeating: 1.0, count: 8), modelID: "test-model", limit: 5)
        #expect(floatHits.isEmpty,
                "a refused batch writes no float row; float hits: \(floatHits.count)")
    }
}

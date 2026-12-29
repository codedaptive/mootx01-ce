import Foundation
import Testing
import PersistenceKit
@testable import SynapseKit

extension WriteMirrorOrderTests {
    @Test(.timeLimit(.minutes(1)))
    func replayOfAStoresOwnFloatWriteLeavesOneLiveNode() async throws {
        let (storage, store, _) = try await seedGraph()
        let (changes, continuation) = AsyncStream<TableChange>.makeStream()
        await store._setResidentNotificationInstallProbe { changes in
            for change in changes { continuation.yield(change) }
        }
        let vector = vectorA
        try await store.addPayload(
            itemID: "replayed", vectorIndex: 0, payload: VectorPayload(floats: vector),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        for await change in changes where change.itemID == "replayed" { break }
        #expect(await store.hnswResidentNodeCounts(for: Self.modelID)?.live == 21)

        // Caller-supplied rows have no local mirror credit, so their committed
        // notification applies the same bytes to the already-resident graph.
        try await store.addPayloads([
            VectorPayloadInput(
                itemID: "replayed", vectorIndex: 0, payload: VectorPayload(floats: vector),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt),
        ], into: storage.rowStore)
        for await change in changes where change.itemID == "replayed" { break }
        _ = try await store.findNearestFloat(probe: vector, modelID: Self.modelID, limit: 5)

        let counts = try #require(await store.hnswResidentNodeCounts(for: Self.modelID))
        #expect(counts.live == 21)
        #expect(counts.total == counts.live)
        continuation.finish()
        await storage.close()
    }
}

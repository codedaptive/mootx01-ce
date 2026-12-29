import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import SynapseKit

// `Slot`: SynapseKitIntegrationTestSupport+RecoveryCells.swift.

@Suite("FlushPublicationTurn")
struct FlushPublicationTurnTests {
    /// A flush waits for a delete's publication turn before completing successfully.
    @Test func flushWaitsForThePublicationTurn() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)
        try await store.beginDeferredIndex()
        try await store.addPayload(
            itemID: "kept-0", vectorIndex: 0,
            payload: VectorPayload(engram: Engram(blocks: 1, 2, 3, 4)),
            modelID: "minilm", modelVersion: "1.0.0", filedAt: Date(timeIntervalSince1970: 0))
        try await store.publishResidentIndex()

        let outcome = Slot<Bool>()
        let flushTask = Slot<Task<Bool, Never>>()
        let observations = Slot<(held: Bool, before: Int, after: Int, finished: Bool)>()
        await store._armWriteMirrorInterleave(at: .binaryApply) { _ in
            let before = await store._publicationTurnStateForTesting()
            flushTask.put(Task {
                let succeeded: Bool
                do {
                    try await store.flush()
                    succeeded = true
                } catch {
                    succeeded = false
                }
                outcome.put(succeeded)
                return succeeded
            })
            var after = before
            for _ in 0..<10_000 {
                await Task.yield()
                after = await store._publicationTurnStateForTesting()
                if outcome.get() != nil || after.waiters >= 1 { break }
            }
            observations.put((before.held, before.waiters, after.waiters, outcome.get() != nil))
        }
        try await store.deleteVectors(keys: [VectorExactKey(itemID: "kept-0", vectorIndex: 0, modelID: "minilm")])

        let observed = observations.get()
        #expect(observed != nil, "the delete must reach the binary apply hook")
        #expect(observed?.held == true, "the delete must hold the publication turn")
        #expect(observed?.before == 0, "the publication turn must start with no waiters")
        #expect(observed?.finished == false, "flush must not finish while delete holds the turn")
        #expect((observed?.after ?? 0) >= 1, "flush must wait for the publication turn")
        let task = try #require(flushTask.get(), "the hook must start flush")
        #expect(await task.value, "flush must succeed after the turn is released")
    }
}

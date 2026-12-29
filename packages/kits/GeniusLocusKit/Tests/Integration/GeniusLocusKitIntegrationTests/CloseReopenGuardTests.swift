import Foundation
import GeniusLocusKitTestSupport
import CorpusKit
import LocusKit
import SubstrateTypes
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

private extension GeniusLocusKit {
    /// The state a running `close` holds between dropping the registry entry
    /// and its deferred removal from `closingHandles`.
    func beginCloseWindow(_ handle: EstateHandle) {
        registry[handle] = nil
        closingHandles.insert(handle)
    }

    func endCloseWindow(_ handle: EstateHandle) {
        closingHandles.remove(handle)
    }
}

@Suite struct CloseReopenGuardTests {
    // The window is hand-built, as withCloseWindow does: this pins open's
    // refusal of a handle in closingHandles. That close empties the set on
    // exit is pinned by EstateCloseCompletenessTests' close-then-reopen.
    @Test("open refuses a handle in the close window, and opens it once the window ends")
    func openRefusesEstateWhileCloseRuns() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "close-reopen-guard")
        let keys = InMemoryEstateIdentityKeyStore()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
        await kit.beginCloseWindow(handle)
        await #expect(throws: GeniusLocusKitError.duplicateEstate(estateUUID: handle.estateUUID)) {
            _ = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
        }
        await kit.endCloseWindow(handle)
        let reopened = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
        #expect(reopened == handle)
    }

    @Test("destroy refuses a running close without clearing the index or vectors")
    func destroyRefusesWhileCloseRuns() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "destroy-close-window")
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "Destroy close window", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: testSupportEstateInstant)
        let estate = try await kit.estate(for: handle)
        let corpus = try #require(await kit.corpusKits[handle])
        let vectors = try #require(await kit.vectorStores[handle])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let body = "osmium iridium platinum dense transition metal element"
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: body, channel: .typed, room: "destroy-close-window", latticeAnchor: .udc("000"),
            addedBy: "destroy-close-window", embeddingModelID: "test-model-v1"), now: now)
        try await corpus.indexContent(id: drawer.id, now: now)
        try await vectors.writeSpanVectors(itemID: drawer.id, modelID: "test-model-v1", modelVersion: "1.0",
            spans: [SpanVectorInput(index: 0, int8: [10, 20], scale: 0.1, startWord: 0, endWord: 7,
                contentVersion: SpanContentVersion.fnv1a64(body))], filedAt: now)
        let query = "platinum dense transition metal"
        #expect(try await corpus.recall(query, limit: 10, now: now).contains { $0.id == drawer.id })
        let vectorCount = try await storage.rowStore.count(table: "vectors", where: nil)
        try #require(vectorCount > 0)

        await kit.beginCloseWindow(handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.destroy(storage: storage, handle: handle)
        }
        #expect(try await corpus.recall(query, limit: 10, now: now).contains { $0.id == drawer.id })
        #expect(try await storage.rowStore.count(table: "vectors", where: nil) == vectorCount)
        await kit.endCloseWindow(handle)
        await kit.restoreFactEncodingEstate(estate, for: handle)
        try await kit.close(handle)
    }
}

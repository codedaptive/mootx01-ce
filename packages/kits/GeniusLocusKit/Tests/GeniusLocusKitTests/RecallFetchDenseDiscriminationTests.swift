import CorpusKit
import CorpusKitProviders
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

private struct ContractVectorProvider: EmbeddingProvider {
    let modelID: String
    let modelVersion = "1.0"
    let lowCosine: Float
    func embed(_ text: String) async throws -> Engram { .zero }
    func embedFloat(_ text: String) async throws -> [Float] {
        if text != "lower document" { return [1, 0] }
        return [lowCosine, sqrt(1 - lowCosine * lowCosine)]
    }
}

@Suite("Recall fetch dense discrimination", .serialized)
struct RecallFetchDenseDiscriminationTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func open() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "step4-contract")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (kit, handle)
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ text: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "contracts",
            latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test", eventTime: now), now: now)
    }

    private func discrimination(_ lows: [Float]) async throws -> Float {
        let (kit, handle) = try await open()
        let models: [EmbeddingModel] = lows.enumerated().map { index, low in
            .lsa(provider: ContractVectorProvider(modelID: "contract-model-\(index)", lowCosine: low))
        }
        let corpus = try await attachedCorpus(kit, handle, models: models)
        for text in ["upper document", "lower document"] {
            let drawer = try await capture(kit, handle, text)
            try await corpus.indexContent(id: drawer.id, now: now)
        }
        try await kit.registerCorpus(corpus, for: handle)
        let request = GLKRecallRequest(frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
            ordering: .byEventTimeDesc), mode: .unionBest, scoring: .raw, limit: 10,
            fallback: .allowDegraded, queryText: "query", origin: .internal)
        return try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: Date(timeIntervalSince1970: 1_800_000_000))
            .fetched.denseDiscriminationFactor
    }

    @Test func denseDiscriminationFactorZeroSpreadIsZero() async throws {
        #expect(try await discrimination([1]) == 0)
    }
    @Test func denseDiscriminationFactorAboveThresholdIsOne() async throws {
        #expect(try await discrimination([0.7]) == 1)
    }
    @Test func denseDiscriminationFactorAtThresholdIsOne() async throws {
        #expect(abs(try await discrimination([0.85]) - 1) < 0.0001)
    }
    @Test func denseDiscriminationFactorFivePercentSpreadIsOneThird() async throws {
        #expect(abs(try await discrimination([0.95]) - 1 / 3) < 0.0001)
    }
    @Test func denseDiscriminationFactorAveragesTwoSignals() async throws {
        #expect(abs(try await discrimination([1, 0.9]) - 1 / 3) < 0.0001)
    }
    @Test func denseDiscriminationFactorWithoutADenseLaneIsOne() async throws {
        // Leave the estate without a registered corpus so no dense lane is available.
        let (kit, handle) = try await open()
        let request = GLKRecallRequest(frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
            ordering: .byEventTimeDesc), mode: .unionBest, scoring: .raw, limit: 10,
            fallback: .allowDegraded, queryText: "query", origin: .internal)
        let fetched = try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
        #expect(fetched.reads.denseNearestReads == 0)
        #expect(fetched.denseDiscriminationFactor == 1)
    }

}

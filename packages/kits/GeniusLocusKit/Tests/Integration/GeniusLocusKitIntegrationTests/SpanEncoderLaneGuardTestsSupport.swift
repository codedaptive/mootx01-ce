import Foundation
import Testing
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderLaneIntegrationGuardTests support: the encoder whose batch and fallback both fail, and the
// fact-debt counting estate the owed and deferred cases open.

actor FatalFallbackEncoder: SpanEncoder {
    nonisolated let spec: EncoderModelSpec = .floor
    private(set) var calls = 0
    func encodeQuery(_ text: String) async throws -> [Float] { [] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        calls += 1
        if calls == 1 { throw EncoderError.inferenceFailed("batch") }
        throw EncoderError.modelDead("fallback")
    }
}

actor QuiescingBatchEncoder: SpanEncoder {
    nonisolated let spec = EncoderModelSpec(modelID: "deferred-test", modelVersion: "v1", dim: 2,
                                           queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "test",
                                           windowWords: 4, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let draining: Bool
    private(set) var batches = 0

    init(kit: GeniusLocusKit, handle: EstateHandle, draining: Bool) {
        self.kit = kit
        self.handle = handle
        self.draining = draining
    }

    func encodeQuery(_ text: String) async throws -> [Float] { [0.5, 0.5] }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        batches += 1
        if batches == 1 {
            if draining {
                await kit.forceMountState(.draining, for: handle)
            } else {
                try await kit.quiesce(handle)
            }
        }
        return spans.map { _ in [0.5, 0.5] }
    }
}

extension SpanEncoderLaneIntegrationGuardTests {
    func countingKit(owner: String) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate, FactDebtCountingStorage) {
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = FactDebtCountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: credentials, now: now)
        let estate = try await kit.estate(for: handle)
        let vectors = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectors.open(schema: VectorStore.schemaDeclaration)
        await kit.registerVectorStore(VectorStore(storage: vectors), for: handle)
        return (kit, handle, estate, storage)
    }
}

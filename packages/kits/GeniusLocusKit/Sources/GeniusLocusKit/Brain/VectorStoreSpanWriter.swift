import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

internal struct VectorStoreSpanWriter: SpanVectorWriter {
    let store: VectorStore
    /// `filed_at` for every span row written by this cycle.
    let filedAt: Date
    func writeSpanVectors(
        itemID: String,
        modelID: String,
        modelVersion: String,
        spans: [SpanVectorInput]
    ) async throws {
        try await store.writeSpanVectors(
            itemID: itemID, modelID: modelID, modelVersion: modelVersion,
            spans: spans, filedAt: filedAt)
    }
    func writeSpanVectors(_ writes: [SpanVectorWrite]) async throws {
        try await store.writeSpanVectors(writes, filedAt: filedAt)
    }
    func beginBatch() async throws { try await store.beginDeferredIndex() }
    func endBatch() async throws { try await store.publishResidentIndex() }
}

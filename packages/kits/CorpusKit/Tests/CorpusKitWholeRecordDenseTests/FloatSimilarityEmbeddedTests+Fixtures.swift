import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import SynapseKit
import EngramLib

extension FloatSimilarityEmbeddedTests {
    static let embeddedNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// A deterministic 8-d direction per text (FNV-1a of the bytes spread over
    /// eight components), so distinct texts have distinct, non-orthogonal
    /// cosines and every similarity in the map is a different value.
    struct SpreadEmbeddingProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID: String
        let modelVersion: String = "1.0.0"

        func embed(_ text: String) async throws -> Engram { Engram.zero }

        func embedFloat(_ text: String) async throws -> [Float] {
            var hash = text.utf8.reduce(UInt64(14_695_981_039_346_656_037)) { acc, b in
                (acc ^ UInt64(b)) &* 1_099_511_628_211
            }
            var v = [Float](repeating: 0, count: 8)
            for i in 0..<8 {
                v[i] = Float(hash & 0xFF) / 255.0 + 0.1
                hash >>= 8
            }
            return v
        }
    }

    /// A provider whose embedding is always empty: its float lane is dark.
    struct EmptyEmbeddingProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID: String = "test-empty-v1"
        let modelVersion: String = "1.0.0"
        func embed(_ text: String) async throws -> Engram { Engram.zero }
        func embedFloat(_ text: String) async throws -> [Float] { [] }
    }

    /// Two held signals over five indexed documents.
    static func makeTwoSignalEngine() async throws -> CorpusContentEngine {
        let storage = try makeScratchStorage()
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: store,
            models: [.randomIndexing(provider: SpreadEmbeddingProvider(modelID: "test-spread-a")),
                     .randomIndexing(provider: SpreadEmbeddingProvider(modelID: "test-spread-b"))])
        for (i, text) in ["alpha beta", "gamma delta", "epsilon", "zeta eta theta", "iota"].enumerated() {
            _ = try await store.put(text, id: "doc\(i)", now: embeddedNow)
            try await engine.indexContent(id: "doc\(i)", now: embeddedNow)
        }
        return engine
    }
}

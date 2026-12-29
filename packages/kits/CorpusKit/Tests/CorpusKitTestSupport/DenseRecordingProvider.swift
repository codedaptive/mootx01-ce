// An embedding provider that records each text passed to `embedPair`, for the dense-text
// suites (unit DenseTextExcludesFactsTests, integration DenseTextDrainTests).
import Foundation
import CorpusKit
import EngramLib
import SynapseKit

public actor DenseRecordingProvider: EmbeddingProvider {
    public nonisolated let modelID = "dense-facts-test"
    public nonisolated let modelVersion = "1.0.0"
    private var inputs: [String] = []

    public init() {}

    private nonisolated var base: FloatSimHashEmbeddingProvider {
        FloatSimHashEmbeddingProvider(modelID: modelID, modelVersion: modelVersion, projectionSeed: 1) { text in
            text.contains("louvre") ? [0, 1] : [1, 0]
        }
    }

    public func embed(_ text: String) async throws -> Engram { try await base.embed(text) }
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        inputs.append(text)
        return try await base.embedPair(text)
    }
    public func recordedInputs() -> [String] { inputs }
}

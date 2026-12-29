import CorpusKit

// MarkContainerCentroidsDirtyTests support: the fixed two-dimension span encoder and the marker scenarios.

struct DirtyMarkerEncoder: SpanEncoder {
    let spec = EncoderModelSpec(modelID: "dirty-marker-w60", modelVersion: "1.0", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "dirty-marker",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0] } }
}

enum DirtyMarkerCase: String, CaseIterable, Sendable {
    case mutateDirty, withdrawDirty, reanchorDirty, mutateClean
}

import EngramLib
import Foundation
import SynapseKit

/// Deterministic 384-d float provider using Unicode-scalar-based cosine mixing.
///
/// Produces distinct, content-dependent vectors so the dense lane carries real
/// signal without requiring any trained model. Its `modelID` names the dense
/// lane slot (the storage key is "dense:<modelID>"); tests that assert on lane
/// names must use the matching ID.
///
/// Both `embed()` and `embedFloat()` are live:
/// - `embedFloat()` returns the raw 384-d cosine-mix vector for float lane recall.
/// - `embed()` projects that vector through `FloatSimHash` (via the inner
///   `FloatSimHashEmbeddingProvider`) to produce a distinct Engram, so that
///   `corpus.embed()` —  which calls `embed()` — stores a discriminating
///   Hamming fingerprint rather than the all-zeros identity.
public struct HashFloatProvider: EmbeddingProvider, @unchecked Sendable {

    /// Stable test seed ("HashTest" bytes). All tests that compare Hamming
    /// similarity depend on this seed being fixed — do NOT change it.
    private static let projectionSeed: UInt64 = 0x4861_7368_5465_7374

    /// Inner provider that owns the float→Engram projection path.
    private let inner: FloatSimHashEmbeddingProvider

    public var modelID: String { inner.modelID }
    public var modelVersion: String { inner.modelVersion }

    public init(modelID: String = "test-hash-v1") {
        let id = modelID
        inner = FloatSimHashEmbeddingProvider(
            modelID: id,
            modelVersion: "1.0.0",
            projectionSeed: HashFloatProvider.projectionSeed,
            inference: { text in
                guard !text.isEmpty else { return [] }
                // Unicode-scalar cosine mixing: each scalar contributes a
                // sinusoidal wave to the output vector. Documents that share
                // scalars (characters) accumulate overlapping contributions,
                // making their float vectors — and the resulting Engrams —
                // more similar.
                var v = [Float](repeating: 0.0, count: 384)
                for scalar in text.unicodeScalars {
                    let tok = Int32(bitPattern: scalar.value)
                    let key = Float(((tok % 251) + 251) % 251 + 1)
                    for j in 0..<v.count {
                        v[j] += Foundation.cos(key * (Float(j) + 1.0) * 0.1)
                    }
                }
                return v
            }
        )
    }

    public func embed(_ text: String) async throws -> Engram {
        // Delegate to the inner FloatSimHashEmbeddingProvider, which runs
        // the inference closure and then projects the float vector through
        // FloatSimHash to produce a content-dependent Engram.
        try await inner.embed(text)
    }

    public func embedFloat(_ text: String) async throws -> [Float] {
        try await inner.embedFloat(text)
    }
}

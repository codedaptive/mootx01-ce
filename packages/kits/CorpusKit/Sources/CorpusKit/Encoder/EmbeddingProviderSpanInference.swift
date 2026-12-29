// EmbeddingProviderSpanInference.swift
//
// `SpanInference` over any SynapseKit `EmbeddingProvider` whose `embedFloat`
// returns the pooled vector.

import Foundation
import SynapseKit

/// `SpanInference` over any `EmbeddingProvider` whose `embedFloat` returns
/// the pooled vector (MiniLM, the NL providers).
///
/// Runs `embedFloat` once per text: the provider's own inference seam is
/// the batch unit, so there is no second batching layer to disagree with
/// the model's. Provider errors surface as `EncoderError.inferenceFailed`.
public struct EmbeddingProviderSpanInference<Provider: EmbeddingProvider>: SpanInference {
    /// The wrapped provider.
    public let provider: Provider

    /// Wrap `provider`.
    public init(_ provider: Provider) {
        self.provider = provider
    }

    public func pooledBatch(_ texts: [String]) async throws -> [[Float]] {
        var out: [[Float]] = []
        out.reserveCapacity(texts.count)
        for text in texts {
            do {
                out.append(try await provider.embedFloat(text))
            } catch {
                throw EncoderError.inferenceFailed(
                    "\(provider.modelID): \(String(describing: error))")
            }
        }
        return out
    }
}

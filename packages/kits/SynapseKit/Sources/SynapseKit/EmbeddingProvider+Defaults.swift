import EngramLib
import Foundation

public extension EmbeddingProvider {
    /// Default opt-out for the float lane: a provider that does not
    /// produce a dense float vector throws `embeddingFailed`. Float
    /// embeddings are opt-in — only providers that override this method
    /// (returning the pooled vector from their inference pass) support
    /// the float lane. Throwing rather than synthesising a vector keeps
    /// the contract explicit: a caller that asks for `embedFloat` on an
    /// unsupporting provider learns so immediately instead of recalling
    /// against meaningless coordinates.
    func embedFloat(_ text: String) async throws -> [Float] {
        throw SynapseKitError.embeddingFailed(
            "embedFloat is not supported by this provider (modelID=\(modelID)); the float lane is opt-in")
    }

    /// Default `embedPair`: two inference passes (`embed` then `embedFloat`).
    /// The float-lane opt-out (a throwing `embedFloat`) is swallowed to `[]`,
    /// matching the ingest call site's `try?` contract.
    func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let engram = try await embed(text)
        let floats = (try? await embedFloat(text)) ?? []
        return (engram, floats)
    }

    /// Default sequential implementation of `embedBatch`. Providers
    /// with batched inference paths should override.
    func embedBatch(_ texts: [String]) async throws -> [Engram] {
        var out: [Engram] = []
        out.reserveCapacity(texts.count)
        for t in texts {
            out.append(try await embed(t))
        }
        return out
    }
}

#if APPLE_ENCODERS
// Apple encoder test — compiled only when AppleEncoders trait is on.
// See Package.swift for the trait.
// NeuralEmbedProviderTests.swift
//
// Contract test for NeuralEmbedProvider: a fixed string yields a float vector
// of the expected dimension, under the engine-neutral model id "neural-embed-v1".
//
// ## Graceful skip
//
// The enabled trait reports a skip when the English OS word embedding
// model is absent.
//
// Gated `#if canImport(NaturalLanguage)`, so it compiles to an empty file
// off Apple platforms.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib
import SynapseKit

@Suite("NeuralEmbedProvider — engine-neutral Swift twin")
struct NeuralEmbedProviderTests {

    /// Fixed string → non-empty vector whose dimension equals the OS
    /// word-embedding model's dimension, under model id "neural-embed-v1".
    @Test(.enabled(if: NLEmbedding.wordEmbedding(for: .english) != nil,
                   "Requires the English word embedding model"))
    func fixedStringProducesExpectedDimensionVector() async throws {
        // Expected dimension comes from the OS model itself — the provider
        // mean-pools word vectors, so its output dimension MUST equal
        // NLEmbedding.wordEmbedding(for: .english).dimension.
        let osModel = try #require(NLEmbedding.wordEmbedding(for: .english))
        let provider = NeuralEmbedProvider()
        #expect(provider.modelID == "neural-embed-v1")

        let v = try await provider.embedFloat(
            "The estate coordinator provisions embedding providers at open time."
        )
        #expect(!v.isEmpty)
        #expect(v.count == osModel.dimension)
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS

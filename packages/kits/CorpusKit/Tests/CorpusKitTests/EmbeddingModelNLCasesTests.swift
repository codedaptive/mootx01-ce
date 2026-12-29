#if APPLE_ENCODERS
// Apple encoder test — compiled only when AppleEncoders trait is on.
// See Package.swift for the trait.
// EmbeddingModelNLCasesTests.swift
//
// Tests that the NL EmbeddingModel cases are not trainable.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib

// Package minimum macOS 27 / iOS 27 — all NL APIs unconditionally available.
@Suite("EmbeddingModel — NL cases")
struct EmbeddingModelNLCasesTests {

    @Test("nlEmbedding case is not trainable (no TrainableEmbeddingBasis)")
    func nlEmbeddingNotTrainable() {
        let model = EmbeddingModel.nlEmbedding(provider: NLEmbeddingProvider())
        #expect(!model.isTrainable,
                "NLEmbeddingProvider is item-local; it must not report as trainable")
    }

    @Test("nlContextualEmbedding case is not trainable")
    func nlContextualEmbeddingNotTrainable() {
        let model = EmbeddingModel.nlContextualEmbedding(provider: NLContextualEmbeddingProvider())
        #expect(!model.isTrainable,
                "NLContextualEmbeddingProvider is item-local; it must not report as trainable")
    }

}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS

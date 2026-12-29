#if APPLE_ENCODERS
// Apple encoder test — compiled only when AppleEncoders trait is on.
// See Package.swift for the trait. The test strategy for both NaturalLanguage providers
// is in NLEmbeddingProviderTests.swift. The not-trainable cases for both NL providers
// are in EmbeddingModelNLCasesTests.swift.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - NLContextualEmbeddingProvider tests
// ─────────────────────────────────────────────────────────────────────────────

// The package minimum is macOS 27 / iOS 27, which is above NLContextualEmbedding's
// availability floor (macOS 13 / iOS 16) — so no @available guard needed here.
@Suite("NLContextualEmbeddingProvider")
struct NLContextualEmbeddingProviderTests {

    // MARK: Model ID / Version / Seed

    @Test("modelID and modelVersion are canonical")
    func modelIDAndVersion() {
        let provider = NLContextualEmbeddingProvider()
        #expect(provider.modelID == "apple-nlcontextual-v1")
        #expect(provider.modelVersion == "1.0.0")
    }

    @Test("projection seed matches nlContextualEmbeddingProjectionSeed constant")
    func projectionSeedConstant() {
        // Must encode "APNLCTX1" in ASCII.
        #expect(nlContextualEmbeddingProjectionSeed == 0x4150_4E4C_4354_5831)
    }

    // MARK: Empty-input contract

    @Test("embed empty string returns .zero")
    func embedEmptyString() async throws {
        let provider = NLContextualEmbeddingProvider()
        let result = try await provider.embed("")
        #expect(result == .zero)
    }

    @Test("embedFloat empty string returns []")
    func embedFloatEmptyString() async throws {
        let provider = NLContextualEmbeddingProvider()
        let result = try await provider.embedFloat("")
        #expect(result.isEmpty)
    }

    @Test("embedPair empty string returns (.zero, [])")
    func embedPairEmptyString() async throws {
        let provider = NLContextualEmbeddingProvider()
        let (engram, floats) = try await provider.embedPair("")
        #expect(engram == .zero)
        #expect(floats.isEmpty)
    }

    // MARK: Graceful absent-lane behaviour (asset may not be downloaded)
    //
    // NLContextualEmbedding requires a downloadable asset. We CANNOT assume
    // the asset is present in CI. The core safety invariant is that the provider
    // NEVER crashes when the asset is absent — it simply opts out.

    @Test("embedFloat returns [] gracefully when asset is absent or unavailable",
          .enabled(if: NLContextualEmbedding(language: .english)?.hasAvailableAssets != true, "Requires the English contextual embedding asset to be absent"))
    func embedFloatAbsentAsset() async throws {
        // Asset is absent — verify the opt-out contract holds.
        let provider = NLContextualEmbeddingProvider(language: .english)
        // Must not throw, must not crash.
        let floats = try await provider.embedFloat("Some sample text for contextual embedding.")
        #expect(floats.isEmpty,
                "expected [] when the contextual embedding asset is not downloaded")
    }

    @Test("embed returns .zero gracefully when asset is absent or unavailable",
          .enabled(if: NLContextualEmbedding(language: .english)?.hasAvailableAssets != true, "Requires the English contextual embedding asset to be absent"))
    func embedAbsentAsset() async throws {
        let provider = NLContextualEmbeddingProvider(language: .english)
        let engram = try await provider.embed("Some sample text.")
        #expect(engram == .zero,
                "expected Engram.zero when the contextual embedding asset is not downloaded")
    }

    // MARK: Present path (only runs when asset is available)

    @Test("embedFloat returns non-empty vector when contextual asset is available",
          .enabled(if: NLContextualEmbedding(language: .english)?.hasAvailableAssets == true, "Requires the English contextual embedding asset"))
    func embedFloatPresent() async throws {
        let provider = NLContextualEmbeddingProvider(language: .english)
        let floats = try await provider.embedFloat("The transformer produces contextual token representations.")
        #expect(!floats.isEmpty, "expected a non-empty float vector when contextual asset is available")
    }

    @Test("embedFloat result is L2-normalised when contextual asset is available",
          .enabled(if: NLContextualEmbedding(language: .english)?.hasAvailableAssets == true, "Requires the English contextual embedding asset"))
    func embedFloatIsNormalisedWhenPresent() async throws {
        let provider = NLContextualEmbeddingProvider(language: .english)
        let floats = try await provider.embedFloat("Contextual embeddings capture token meaning in context.")
        try #require(!floats.isEmpty)
        let magnitude = sqrt(floats.reduce(0) { $0 + $1 * $1 })
        #expect(abs(magnitude - 1.0) < 1e-4,
                "expected L2-normalised contextual vector, got magnitude \(magnitude)")
    }

    @Test("embedPair returns consistent engram and floats when contextual asset is available",
          .enabled(if: NLContextualEmbedding(language: .english)?.hasAvailableAssets == true, "Requires the English contextual embedding asset"))
    func embedPairConsistencyWhenPresent() async throws {
        let provider = NLContextualEmbeddingProvider(language: .english)
        let text = "On-device transformer models for private, local semantic search."
        let (pairEngram, pairFloats) = try await provider.embedPair(text)
        let floatEngram = try await provider.embed(text)
        #expect(pairEngram == floatEngram, "embedPair engram must equal embed(_:) result")
        let directFloats = try await provider.embedFloat(text)
        #expect(pairFloats.count == directFloats.count,
                "embedPair floats dimension must equal embedFloat(_:) result")
    }

    // MARK: Absent language (no contextual model at all for the language)

    @Test("embedFloat returns [] for language with no contextual model")
    func embedFloatAbsentLanguage() async throws {
        // "zxx" (no linguistic content) has no NLContextualEmbedding model.
        let provider = NLContextualEmbeddingProvider(language: NLLanguage(rawValue: "zxx"))
        let floats = try await provider.embedFloat("any text")
        #expect(floats.isEmpty,
                "expected [] for a language with no NLContextualEmbedding model")
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS

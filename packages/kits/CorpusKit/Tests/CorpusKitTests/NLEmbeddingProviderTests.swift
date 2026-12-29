#if APPLE_ENCODERS
// Apple encoder test — compiled only when AppleEncoders trait is on.
// See Package.swift for the trait.
// NLEmbeddingProviderTests.swift
//
// Tests for NLEmbeddingProvider. NLContextualEmbeddingProvider's tests are in
// NLContextualEmbeddingProviderTests.swift; the strategy below covers both. The
// not-trainable cases for both NL providers are in EmbeddingModelNLCasesTests.swift.
//
// These tests are gated `#if canImport(NaturalLanguage)` — they compile
// and run only on Apple platforms where the NaturalLanguage framework is
// available. On Linux/Windows they compile to an empty test file, which
// is the correct outcome: neither provider exists on those platforms.
//
// ## Test strategy
//
// 1. Present path: when NLEmbedding.sentenceEmbedding(for: .english) is
//    non-nil (the English OS model is available — true on macOS 12+ in CI),
//    verify a real non-empty float vector is returned for sample text.
//
// 2. Absent path: when the model is nil for a language the OS doesn't ship
//    (we force-test via a near-zero-probability language code), verify that
//    embedFloat returns [] and embed returns .zero — the graceful opt-out.
//
// 3. Empty-input contract: embedFloat("") returns [], embed("") returns .zero,
//    embedPair("") returns (.zero, []).
//
// 4. Vector properties: non-empty result is L2-normalised (magnitude ≈ 1.0).
//
// 5. ProjectionSeed isolation: NLEmbeddingProvider and NLContextualEmbeddingProvider
//    seeds are distinct (they key to separate storage buckets — invariant I-4).
//
// 6. NLContextualEmbedding availability-guard: when hasAvailableAssets is false
//    (the test machine may not have the asset downloaded), embedFloat returns []
//    gracefully — never crashes. This is the primary safety test for that provider.
//
// opt-in Apple embedding providers reference: Apple NL Embedding Providers.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - NLEmbeddingProvider tests
// ─────────────────────────────────────────────────────────────────────────────

// The package minimum is macOS 27 / iOS 27, which is above the NLEmbedding
// availability floor (macOS 12 / iOS 15) — so no @available guard needed here.
@Suite("NLEmbeddingProvider")
struct NLEmbeddingProviderTests {

    // MARK: Model ID / Version / Seed

    @Test("modelID and modelVersion are canonical")
    func modelIDAndVersion() {
        let provider = NLEmbeddingProvider()
        #expect(provider.modelID == "apple-nlembedding-v1")
        #expect(provider.modelVersion == "1.0.0")
    }

    @Test("projection seed matches nlEmbeddingProjectionSeed constant")
    func projectionSeedConstant() {
        // The constant must encode "APNLEMB1" in ASCII. Verify numerically so
        // any accidental drift in the hex literal is immediately visible.
        #expect(nlEmbeddingProjectionSeed == 0x4150_4E4C_454D_4231)
    }

    // MARK: Empty-input contract

    @Test("embed empty string returns .zero")
    func embedEmptyString() async throws {
        let provider = NLEmbeddingProvider()
        let result = try await provider.embed("")
        #expect(result == .zero)
    }

    @Test("embedFloat empty string returns []")
    func embedFloatEmptyString() async throws {
        let provider = NLEmbeddingProvider()
        let result = try await provider.embedFloat("")
        #expect(result.isEmpty)
    }

    @Test("embedPair empty string returns (.zero, [])")
    func embedPairEmptyString() async throws {
        let provider = NLEmbeddingProvider()
        let (engram, floats) = try await provider.embedPair("")
        #expect(engram == .zero)
        #expect(floats.isEmpty)
    }

    // MARK: Present path (English model)

    @Test("embedFloat returns non-empty vector for English text when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedFloatEnglishPresent() async throws {
        let provider = NLEmbeddingProvider(language: .english)
        let floats = try await provider.embedFloat("The quick brown fox jumps over the lazy dog.")
        // When the model is present, we expect a real vector — not the opt-out empty.
        #expect(!floats.isEmpty, "expected a non-empty float vector for English text")
    }

    @Test("embedFloat result is L2-normalised (magnitude ≈ 1.0) when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedFloatIsNormalised() async throws {
        let provider = NLEmbeddingProvider(language: .english)
        let floats = try await provider.embedFloat("Natural language processing on device.")
        try #require(!floats.isEmpty)
        // L2 magnitude: sqrt(sum(x^2)) should be ≈ 1.0 after normalisation.
        let magnitude = sqrt(floats.reduce(0) { $0 + $1 * $1 })
        #expect(abs(magnitude - 1.0) < 1e-4,
                "expected L2-normalised vector, got magnitude \(magnitude)")
    }

    @Test("embed returns non-.zero Engram for English text when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedEnglishPresent() async throws {
        let provider = NLEmbeddingProvider(language: .english)
        let engram = try await provider.embed("Semantic search on Apple hardware.")
        #expect(engram != .zero, "expected a real Engram for embedded English text")
    }

    @Test("embedPair returns consistent engram and floats when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedPairConsistency() async throws {
        let provider = NLEmbeddingProvider(language: .english)
        let text = "Memory is the treasury and guardian of all things."
        let (pairEngram, pairFloats) = try await provider.embedPair(text)
        let floatEngram = try await provider.embed(text)
        // The Engram from embedPair must match the Engram from embed independently.
        // This verifies embedPair is not taking a shortcut that produces a different
        // projection result.
        #expect(pairEngram == floatEngram,
                "embedPair engram must equal embed(_:) result")
        let directFloats = try await provider.embedFloat(text)
        #expect(pairFloats.count == directFloats.count,
                "embedPair floats dimension must equal embedFloat(_:) result")
    }

    // MARK: Absent path (no model for language)

    @Test("embedFloat returns [] for unsupported language")
    func embedFloatAbsentLanguage() async throws {
        // Use a language code that the OS is extremely unlikely to have a sentence
        // embedding model for. We create a raw NLLanguage value for "zxx" (no
        // linguistic content / not applicable per ISO 639-2), which is not a
        // real natural language and will reliably have no NLEmbedding model.
        let nolangProvider = NLEmbeddingProvider(language: NLLanguage(rawValue: "zxx"))
        let floats = try await nolangProvider.embedFloat("some text that has no model")
        // The provider must opt out gracefully — not crash, not throw.
        #expect(floats.isEmpty,
                "expected [] for a language with no NLEmbedding model (graceful opt-out)")
    }

    @Test("embed returns .zero for unsupported language")
    func embedAbsentLanguage() async throws {
        let nolangProvider = NLEmbeddingProvider(language: NLLanguage(rawValue: "zxx"))
        let engram = try await nolangProvider.embed("some text that has no model")
        #expect(engram == .zero,
                "expected Engram.zero for a language with no NLEmbedding model")
    }
}

#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS

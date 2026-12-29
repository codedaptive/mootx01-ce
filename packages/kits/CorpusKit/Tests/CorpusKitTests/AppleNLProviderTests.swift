#if APPLE_ENCODERS
// Apple encoder test — compiled only when AppleEncoders trait is on.
// See Package.swift for the trait.
// AppleNLProviderTests.swift
//
// Tests for AppleNLProvider — the UNNORMALIZED Apple NL sentence embedding provider.
//
// ## Scope
//
// These tests pin identity and projection seeds, empty-input and absent-language
// opt-out, present-path embeddings, pair consistency and custom identity fields.
// English-model tests use an enabled trait so absent assets report a skip.
//
// Gated `#if canImport(NaturalLanguage)` — compiles to an empty file on
// Linux/Windows (same sanctioned divergence as NLEmbeddingProvider tests).

#if canImport(NaturalLanguage)
import NaturalLanguage
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib
import SynapseKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - AppleNLProvider tests
// ─────────────────────────────────────────────────────────────────────────────

@Suite("AppleNLProvider")
struct AppleNLProviderTests {

    // MARK: - Identity

    @Test("modelID is canonical apple-nl-v1")
    func modelID() {
        let provider = AppleNLProvider()
        #expect(provider.modelID == "apple-nl-v1")
    }

    @Test("modelVersion is 1.0.0")
    func modelVersion() {
        let provider = AppleNLProvider()
        #expect(provider.modelVersion == "1.0.0")
    }

    @Test("modelID differs from NLEmbeddingProvider modelID")
    func modelIDDiffersFromNLEmbeddingProvider() {
        // Two providers that wrap the same OS model must have distinct
        // model IDs so their vectors key to separate storage buckets
        // (invariant I-4 of CORPUSKIT_SPEC).
        let raw = AppleNLProvider()
        let normalised = NLEmbeddingProvider()
        #expect(raw.modelID != normalised.modelID,
                "AppleNLProvider and NLEmbeddingProvider must have distinct model IDs")
    }

    // MARK: - Projection seed

    @Test("appleNLProviderProjectionSeed encodes APNLRAW1")
    func projectionSeedEncoding() {
        // "APNLRAW1" ASCII: 0x41='A', 0x50='P', 0x4E='N', 0x4C='L',
        //                   0x52='R', 0x41='A', 0x57='W', 0x31='1'.
        // If the hex literal drifts the test is immediately visible.
        #expect(appleNLProviderProjectionSeed == 0x4150_4E4C_5241_5731)
    }

    @Test("all three Apple NL provider seeds are mutually distinct")
    func allSeedsMutuallyDistinct() {
        let seeds: Set<UInt64> = [
            appleNLProviderProjectionSeed,
            nlEmbeddingProjectionSeed,
            nlContextualEmbeddingProjectionSeed,
        ]
        #expect(seeds.count == 3,
                "all three Apple NL provider projection seeds must be distinct")
    }

    // MARK: - Empty-input contract

    @Test("embed empty string returns .zero")
    func embedEmptyString() async throws {
        let provider = AppleNLProvider()
        let result = try await provider.embed("")
        #expect(result == .zero)
    }

    @Test("embedFloat empty string returns []")
    func embedFloatEmptyString() async throws {
        let provider = AppleNLProvider()
        let result = try await provider.embedFloat("")
        #expect(result.isEmpty)
    }

    @Test("embedPair empty string returns (.zero, [])")
    func embedPairEmptyString() async throws {
        let provider = AppleNLProvider()
        let (engram, floats) = try await provider.embedPair("")
        #expect(engram == .zero)
        #expect(floats.isEmpty)
    }

    // MARK: - Present path (English model available)

    @Test("embedFloat returns non-empty vector for English text when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedFloatEnglishPresent() async throws {
        let provider = AppleNLProvider(language: .english)
        let floats = try await provider.embedFloat("The quick brown fox jumps over the lazy dog.")
        #expect(!floats.isEmpty, "expected a non-empty float vector for English text")
    }

    @Test("embed returns non-.zero Engram for English text when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedEnglishPresent() async throws {
        let provider = AppleNLProvider(language: .english)
        let engram = try await provider.embed("On-device semantic search without cloud.")
        #expect(engram != .zero, "expected a real Engram for embedded English text")
    }

    // MARK: - embedPair consistency

    @Test("embedPair engram matches embed independently when model available",
          .enabled(if: NLEmbedding.sentenceEmbedding(for: .english) != nil, "Requires the English sentence embedding model"))
    func embedPairEngramConsistency() async throws {
        let provider = AppleNLProvider(language: .english)
        let text = "Persistent on-device knowledge graph retrieval."
        let (pairEngram, pairFloats) = try await provider.embedPair(text)
        let directEngram = try await provider.embed(text)
        let directFloats = try await provider.embedFloat(text)

        #expect(pairEngram == directEngram,
                "embedPair engram must equal embed(_:) result for same text")
        #expect(pairFloats.count == directFloats.count,
                "embedPair floats dimension must equal embedFloat(_:) result")
    }

    // MARK: - Absent path (no model for language)

    @Test("embedFloat returns [] for unsupported language")
    func embedFloatAbsentLanguage() async throws {
        // "zxx" (no linguistic content per ISO 639-2) has no NLEmbedding model.
        let provider = AppleNLProvider(language: NLLanguage(rawValue: "zxx"))
        let result = try await provider.embedFloat("test input for absent language")
        #expect(result.isEmpty,
                "expected [] for a language with no OS embedding model")
    }

    @Test("embed returns .zero for unsupported language")
    func embedAbsentLanguage() async throws {
        let provider = AppleNLProvider(language: NLLanguage(rawValue: "zxx"))
        let result = try await provider.embed("test input for absent language")
        #expect(result == .zero,
                "expected .zero Engram for a language with no OS embedding model")
    }

    @Test("embedPair returns (.zero, []) for unsupported language")
    func embedPairAbsentLanguage() async throws {
        let provider = AppleNLProvider(language: NLLanguage(rawValue: "zxx"))
        let (engram, floats) = try await provider.embedPair("test input")
        #expect(engram == .zero)
        #expect(floats.isEmpty)
    }

    // MARK: - EmbeddingProvider conformance

    @Test("AppleNLProvider conforms to EmbeddingProvider")
    func conformsToEmbeddingProvider() {
        // A type-check at compile time — if this file compiles, the conformance
        // is satisfied. This test documents the intent explicitly.
        let provider: any EmbeddingProvider = AppleNLProvider()
        #expect(provider.modelID == "apple-nl-v1")
    }

    // MARK: - Custom initialiser parameters

    @Test("custom modelID is preserved")
    func customModelID() {
        let provider = AppleNLProvider(modelID: "apple-nl-test")
        #expect(provider.modelID == "apple-nl-test")
    }

    @Test("custom modelVersion is preserved")
    func customModelVersion() {
        let provider = AppleNLProvider(modelVersion: "2.0.0")
        #expect(provider.modelVersion == "2.0.0")
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS

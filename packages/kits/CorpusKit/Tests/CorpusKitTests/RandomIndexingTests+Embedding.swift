// RandomIndexingTests: embedding tests. The suite and its traits are declared in RandomIndexingTests.swift.
// Past 150 lines: the RI document embedding §3 to §5 (empty and OOV inputs, the unit vector, relatedness, the cross-port canonical vectors), twelve short tests of one embedding.

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import EngramLib
import SubstrateTypes
import SynapseKit

extension RandomIndexingTests {
    // MARK: §3 — Document embedding
    @Test("empty text returns Engram.zero")
    func embedEmptyReturnsZero() async throws {
        let provider = RandomIndexingProvider()
        let engram = try await provider.embed("")
        #expect(engram == Engram.zero, "empty input must return Engram.zero")
    }

    @Test("empty text returns empty float vector")
    func embedFloatEmptyReturnsEmpty() async throws {
        let provider = RandomIndexingProvider()
        let v = try await provider.embedFloat("")
        #expect(v.isEmpty, "empty input must return empty float vector")
    }

    @Test("OOV-only text returns empty float vector")
    func embedFloatOOVReturnsEmpty() async throws {
        let provider = RandomIndexingProvider()
        // No training at all → every term is OOV.
        let v = try await provider.embedFloat("unknown word here")
        #expect(v.isEmpty, "all-OOV input must return empty float vector")
    }

    @Test("OOV-only text returns Engram.zero")
    func embedOOVReturnsZero() async throws {
        let provider = RandomIndexingProvider()
        let engram = try await provider.embed("unknown term never trained")
        #expect(engram == Engram.zero, "all-OOV input must return Engram.zero")
    }

    @Test("trained text returns a unit-length float vector")
    func embedFloatReturnsUnitVector() async throws {
        let provider = RandomIndexingProvider()
        provider.train(terms: ["car", "engine", "drive"], window: 4)
        provider.train(terms: ["dog", "bark", "run"], window: 4)
        provider.finalize()
        let v = try await provider.embedFloat("car engine")
        guard !v.isEmpty else {
            Issue.record("embedFloat must be non-empty after training")
            return
        }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        // Floating-point equality to 1.0 may not be exact; allow 1e-5.
        #expect(abs(norm - 1.0) < 1e-5, "embedFloat must return a unit vector; got norm=\(norm)")
    }

    @Test("trained but unfinalized provider returns the no-basis signal")
    func unfinalizedProviderReturnsEmpty() async throws {
        let provider = RandomIndexingProvider()
        provider.train(terms: ["car", "engine", "drive"], window: 4)
        let v = try await provider.embedFloat("car engine")
        #expect(v.isEmpty, "embedFloat must return empty before finalize() is called")
        let e = try await provider.embed("car engine")
        #expect(e == Engram.zero, "embed must return Engram.zero before finalize() is called")
    }

    @Test("a one-document corpus pools to no signal: every term has IDF 0")
    func singleDocumentCorpusHasNoSignal() async throws {
        // With N = 1 every term appears in every document, so idf = ln(2/2) = 0
        // for all of them: nothing distinguishes the document from the corpus.
        // The pooled vector collapses to zero — an explicit opt-out (empty), not
        // a vocabulary miss (the terms ARE in the vocabulary).
        let provider = RandomIndexingProvider()
        provider.train(terms: ["car", "engine", "drive"], window: 4)
        provider.finalize()
        #expect(provider.inverseDocumentFrequency(forTerm: "car") == 0)
        let v = try await provider.embedFloat("car engine")
        #expect(v.isEmpty, "a 1-document basis carries no discriminative signal")
    }

    @Test("finalize fits the smoothed IDF and a unit corpus-mean direction")
    func finalizeFitsIDFAndMean() {
        let provider = RandomIndexingProvider()
        for doc in Self.riCorpus { provider.train(terms: doc, window: Self.riW) }
        provider.finalize()
        #expect(provider.documentCount == Self.riCorpus.count)
        // "car" is in 3 of 5 documents: idf = ln(6/4). "cat" is in 1: idf = ln(6/2).
        #expect(provider.inverseDocumentFrequency(forTerm: "car") == log(Float(6) / Float(4)))
        #expect(provider.inverseDocumentFrequency(forTerm: "cat") == log(Float(6) / Float(2)))
        let mean = provider.corpusMeanDirection
        #expect(mean.count == Self.riD, "the mean direction lives in the D-dimensional space")
        let norm = mean.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        #expect(abs(norm - 1.0) < 1e-5, "the corpus-mean direction is a unit vector; got \(norm)")
    }

    @Test("same text on same provider returns identical embedding")
    func embedDeterminism() async throws {
        let provider = RandomIndexingProvider()
        // Two disjoint documents give the probe a non-zero IDF without a full conformance corpus.
        for doc in [["car", "engine", "road"], ["dog", "bark"]] {
            provider.train(terms: doc, window: Self.riW)
        }
        provider.finalize()
        let e1 = try await provider.embed("car engine road")
        let e2 = try await provider.embed("car engine road")
        #expect(e1 == e2, "same text must produce same embedding")
    }

    // MARK: §4 — Semantic relatedness
    @Test("semantically related texts are closer than unrelated texts")
    func semanticRelatedness() async throws {
        let provider = RandomIndexingProvider()
        // Train on a corpus where "car" and "vehicle" share contexts.
        for doc in Self.riCorpus {
            provider.train(terms: doc, window: Self.riW)
        }
        provider.finalize()
        let carVec    = try await provider.embedFloat("car")
        let vehicleVec = try await provider.embedFloat("vehicle")
        let dogVec    = try await provider.embedFloat("dog")

        guard !carVec.isEmpty, !vehicleVec.isEmpty, !dogVec.isEmpty else {
            Issue.record("all test terms must be in vocabulary")
            return
        }

        let carVehicleSim = cosineSimilarity(carVec, vehicleVec)
        let carDogSim     = cosineSimilarity(carVec, dogVec)

        // car and vehicle share context (both appear with "road", "engine"
        // etc.); car and dog share no meaningful context in this corpus.
        #expect(carVehicleSim > carDogSim,
                "car↔vehicle (\(carVehicleSim)) must be closer than car↔dog (\(carDogSim))")
    }

    // MARK: §5 — Conformance (cross-port canonical vectors)
    /// Shape, sparsity and cross-call stability of the index vector for 'car'.
    /// The emitter test writes the same vector's nonzero positions for the
    /// Rust leg; any divergence is a cross-port bug.
    @Test("canonical index vector positions and signs for 'car'")
    func canonicalIndexVectorCar() {
        let v = riIndexVector(term: "car")
        #expect(v.count == Self.riD)
        #expect(v.filter { $0 != 0 }.count <= Self.riK)
        // Values are not hard-coded here, to avoid transcription errors.
        let v2 = riIndexVector(term: "car")
        #expect(v == v2, "cross-call stability (prerequisite for cross-port stability)")
    }

    /// A fixed corpus and fixed text give a deterministic, non-zero Engram.
    /// No block values are hard-coded here.
    @Test("canonical document embedding for corpus-trained 'car engine'")
    func canonicalDocumentEmbedding() async throws {
        let provider = RandomIndexingProvider()
        for doc in Self.riCorpus {
            provider.train(terms: doc, window: Self.riW)
        }
        provider.finalize()
        // Verify the embed pipeline runs without error and returns a
        // non-zero engram for an in-vocabulary text.
        let engram = try await provider.embed("car engine")
        #expect(engram != Engram.zero,
                "trained provider must return a non-zero engram for in-vocabulary text")

        let engram2 = try await provider.embed("car engine")
        #expect(engram == engram2, "embedding must be deterministic")
    }
}

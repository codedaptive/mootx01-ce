import CorpusKitTestSupport
import Foundation
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - Shared constant

let testNow = Date(timeIntervalSince1970: 1_700_000_000)

// MARK: - Model helpers
//
// These helpers mirror makeDirectionalCorpus / makeFloatCorpus in this target's
// FloatLaneOutcomeTests.swift, but are parameterised so CorpusContentEngine tests
// can use them via `models: [...]`. The capture target's same-named file contains
// the exclusive telemetry assertions.
//
// Each helper wraps an EmbeddingProvider conformer in a pass-through
// `.randomIndexing(provider:)` slot (a non-trainable provider there is a
// stateless slot): directional → one-hot 384-d by FNV-1a hash of UTF-8
// bytes; uniform → all-ones 384-d.

/// One-hot 384-d provider keyed by FNV-1a hash of text UTF-8 bytes mod 384.
/// Texts with different content land on orthogonal directions (cosine ≈ 0.0).
/// Identical texts land on the same direction (cosine 1.0).
/// Used for CONTRASTIVE fixtures: one winner, several orthogonal distractors.
struct DirectionalEmbeddingProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "test-directional-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        var v = [Float](repeating: 0.0, count: 384)
        let hash = text.utf8.reduce(UInt64(14_695_981_039_346_656_037)) { acc, b in
            (acc ^ UInt64(b)) &* 1_099_511_628_211
        }
        v[Int(hash % 384)] = 1.0
        return v
    }
}

/// Uniform-direction 384-d provider: all texts return the same direction vector.
/// Every (query, doc) pair has cosine similarity 1.0.
/// Used for SATURATED fixtures: zero relative spread.
struct UniformEmbeddingProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "test-uniform-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        Array(repeating: 1.0, count: 384)
    }
}

/// Returns an EmbeddingModel backed by DirectionalEmbeddingProvider.
func directionalModel() -> EmbeddingModel {
    .randomIndexing(provider: DirectionalEmbeddingProvider())
}

/// Returns an EmbeddingModel backed by UniformEmbeddingProvider.
func uniformModel() -> EmbeddingModel {
    .randomIndexing(provider: UniformEmbeddingProvider())
}

// MARK: - Engine helper

/// Creates a CorpusContentEngine in standalone mode with the supplied model,
/// together with its backing CorpusDocumentStore.
/// The engine init applies all required migrations internally.
func makeEngine(
    model: EmbeddingModel
) async throws -> (CorpusContentEngine, CorpusDocumentStore) {
    let storage = try makeScratchStorage()
    let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
    let store = CorpusDocumentStore(storage: storage)
    let engine = try await CorpusContentEngine(
        storage: storage, configuration: config, source: store, models: [model])
    return (engine, store)
}

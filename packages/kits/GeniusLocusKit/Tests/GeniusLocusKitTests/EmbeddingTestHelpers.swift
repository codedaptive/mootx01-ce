// EmbeddingTestHelpers.swift
//
// Shared float-embedding stubs for GeniusLocusKit tests. Each is a plain
// `EmbeddingProvider` a test hands to CorpusKit through a pass-through
// `EmbeddingModel` case (`.lsa(provider:)` / `.randomIndexing(provider:)`,
// both of which carry any provider and treat a non-`TrainableEmbeddingBasis`
// one as a stateless slot).
//
// All providers use `modelID` to identify the dense lane slot (the storage key is
// "dense:<modelID>"); tests that assert on lane names must use the matching ID.
// `HashFloatProvider`, which the integration tests share too, is in
// GeniusLocusKitTestSupport.

import EngramLib
import Foundation
import SynapseKit

/// FNV-1a 64-bit hash of a text's first whitespace-separated word.
private func firstWordHash(_ text: String) -> UInt64 {
    let first = text.split(separator: " ", maxSplits: 1, omittingEmptySubsequences: true).first ?? ""
    return first.utf8.reduce(UInt64(14_695_981_039_346_656_037)) { acc, b in
        (acc ^ UInt64(b)) &* 1_099_511_628_211
    }
}

/// One-hot 384-d provider keyed on the FIRST WORD: the word's FNV-1a hash
/// picks the axis and a shared component (`v[0] += 0.5`) pulls every vector
/// toward every other, so a query ranks EVERY document and ranks the one
/// sharing its first word highest. `embed()` is the zero engram: these
/// fixtures steer the float lane alone.
struct FirstWordAxisProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String
    let modelVersion: String = "1.0.0"

    init(modelID: String) { self.modelID = modelID }

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        var v = [Float](repeating: 0, count: 384)
        v[Int(firstWordHash(text) % 384)] = 1.0
        v[0] += 0.5
        return v
    }
}

/// Two-axis 384-d provider keyed on the LEADING CODE POINT: an odd leading
/// scalar ("alpha…") routes to axis 1, an even one ("zeta…") to a distant
/// axis, so only a document that leads like the query aligns with it.
struct TwoAxisProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String
    let modelVersion: String = "1.0.0"

    init(modelID: String) { self.modelID = modelID }

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        let lead = text.unicodeScalars.first?.value ?? 0
        var v = [Float](repeating: 0, count: 384)
        v[lead % 2 == 1 ? 1 : 300] = 1.0
        return v
    }
}

/// Monotonic-angle 384-d provider keyed on WORD COUNT: the direction is
/// `[cos θ, sin θ, 0…]` with `θ = words × 0.018 rad`, so cosine-to-query
/// falls monotonically as a document grows and "most dissimilar" has no ties.
/// 0.018 rad/word sweeps roughly 0…82° over 80 words.
struct WordCountAngleProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String
    let modelVersion: String = "1.0.0"

    init(modelID: String) { self.modelID = modelID }

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        let words = text.split(separator: " ", omittingEmptySubsequences: true).count
        let theta = Float(words) * 0.018
        var v = [Float](repeating: 0, count: 384)
        v[0] = Foundation.cos(theta)
        v[1] = Foundation.sin(theta)
        return v
    }
}

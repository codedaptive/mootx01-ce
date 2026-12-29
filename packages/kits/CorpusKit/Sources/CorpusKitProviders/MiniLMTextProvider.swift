// MiniLMTextProvider.swift
//
// MiniLM-L6 v2 text embedding provider. Tokenization defaults to the
// DeterministicTokenizer. Projection uses SubstrateML.FloatSimHash with a
// stable projection seed owned here, so the same pooled float vector always
// projects to the same engram.
//
// Model loading is the host app's responsibility. This provider takes an
// inference closure, so the kit stays testable without a model bundle.
//
// Conforms to SynapseKit.EmbeddingProvider. The tokenizer is public for
// injection and testing; tokenization stays out of SynapseKit, which is
// pure compute.

import Foundation
import SubstrateTypes
import EngramLib
import CorpusKit
import SynapseKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated primitives listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
import SubstrateML

public struct MiniLMTextProvider: EmbeddingProvider {
    public let modelID: String
    public let modelVersion: String
    public let tokenizer: any Tokenizer
    public let projectionSeed: UInt64

    /// Closure that runs MiniLM inference on tokenized input and
    /// returns the pooled 384-dimensional float vector.
    public let inference: @Sendable ([Int32]) async throws -> [Float]

    public init(
        modelID: String = "minilm-v6",
        modelVersion: String = "1.0.0",
        tokenizer: any Tokenizer = DeterministicTokenizer(vocabID: "minilm-l6-v2"),
        projectionSeed: UInt64 = 0x4D49_4E4C_4D_5F76_31,  // "MINLM_v1"
        inference: @escaping @Sendable ([Int32]) async throws -> [Float]
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.tokenizer = tokenizer
        self.projectionSeed = projectionSeed
        self.inference = inference
    }

    public func embed(_ text: String) async throws -> Engram {
        // EmbeddingProvider contract: empty input MUST return Engram.zero.
        guard !text.isEmpty else { return .zero }
        let tokens = tokenizer.tokenize(text)
        let pooled = try await inference(tokens)
        return FloatSimHash.project(vector: pooled, seed: projectionSeed)
    }

    /// Float lane source: the pooled 384-d vector that `embed(_:)`
    /// computes before `FloatSimHash.project` reduces it to bits. The dense
    /// float lane ranks by cosine over this true embedding, which separates
    /// answer from question echo where the 256-bit SimHash cannot. Empty input
    /// returns `[]` (no dense direction for the empty string), matching the
    /// `EmbeddingProvider.embedFloat` contract.
    public func embedFloat(_ text: String) async throws -> [Float] {
        guard !text.isEmpty else { return [] }
        let tokens = tokenizer.tokenize(text)
        return try await inference(tokens)
    }

    /// Single-pass override: runs inference once and derives both outputs from
    /// the pooled vector, the projected engram and the float-lane vector.
    /// Calling `embed` and `embedFloat` separately would run inference twice,
    /// which is the most expensive double pass for a real NN model. Outputs are
    /// byte-identical to the separate calls: empty input returns `(.zero, [])`,
    /// the engram is `FloatSimHash.project(pooled)`, and the float row is `pooled`.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        guard !text.isEmpty else { return (.zero, []) }
        let tokens = tokenizer.tokenize(text)
        let pooled = try await inference(tokens)
        return (FloatSimHash.project(vector: pooled, seed: projectionSeed), pooled)
    }
}

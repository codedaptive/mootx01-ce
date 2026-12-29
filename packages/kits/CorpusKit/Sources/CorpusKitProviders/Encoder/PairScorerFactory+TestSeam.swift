// PairScorerFactory+TestSeam.swift
//
// The DEBUG-only injectable-inference overload of `PairScorerFactory.make`.

import Foundation
import CorpusKit

#if DEBUG
extension PairScorerFactory {

    // MARK: - Test seam (DEBUG only — not product API)

    /// Build the scorer using an injectable inference constructor.
    ///
    /// Test seam. Not product API. Gated `#if DEBUG` so no release build
    /// exposes it.
    ///
    /// An injected inference brings its own tokenizer, so the directory and
    /// vocabulary guards are bypassed. The seam takes precedence over the
    /// resolver: when this overload is used the production Core AI path is
    /// never reached. The closure is called once with a probe tokenizer to
    /// read `fixedLength`; if clamping applies it is called a second time with
    /// a tokenizer whose `maxTokens` equals the clamped value. Each call
    /// receives the `computeUnit` the production path hands the Core AI seam.
    ///
    /// Production callers use `make(profile:modelDirectory:batchSize:runtimeAccounting:computeUnit:)`.
    public static func make(
        profile: CrossEncoderProfile,
        modelDirectory: URL,
        batchSize: Int = ProviderPairScorer.defaultBatchSize,
        computeUnit: ComputePlacement.Unit = .neuralEngine,
        makeInference: @escaping (URL, WordPieceTokenizer, ComputePlacement.Unit) throws -> any PairInference
    ) async throws -> any PairScorer {
        try await _make(profile: profile, modelDirectory: modelDirectory,
                        batchSize: batchSize, computeUnit: computeUnit, makeInference: makeInference,
                        runtimeAccounting: nil)
    }
}
#endif

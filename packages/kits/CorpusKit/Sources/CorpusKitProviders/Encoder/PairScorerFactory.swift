// PairScorerFactory.swift
//
// Builds the `PairScorer` for a cross-encoder profile from a model
// directory. The factory lives in CorpusKitProviders (not the CorpusKit
// core target) because it instantiates the Core AI runtime; the contract
// types it returns live in the core target so the rerank stage never
// imports the providers.

import Foundation
import CorpusKit

/// Model-directory → `PairScorer`.
public enum PairScorerFactory {

    // MARK: - Public production API

    /// Build the scorer for `profile` from `modelDirectory`.
    ///
    /// Order of checks, each with its own failure class so the one log line
    /// the lifecycle emits names the real cause:
    /// 1. directory and `vocab.txt` present → else `modelUnavailable`;
    /// 2. `sha256(vocab.txt) == profile.tokenizerHash` → else `tokenizerMismatch`;
    /// 3. vocabulary parses (four special tokens) → else `loadFailed`;
    /// 4. the two Core AI assets `<artifactName>-embed.aimodel` and
    ///    `<artifactName>-encode.aimodel` present and loadable through the
    ///    Core AI seam (ADR-029) → else `modelUnavailable` / `loadFailed`.
    ///
    /// `maxTokens` for the tokenizer is clamped to the smaller of
    /// `profile.maxSequence` and the inference's compiled fixed length. The
    /// Core AI seam reports its longest shape (the export's 512, the
    /// profile's maximum), so the clamp fires only for an asset exported
    /// shorter.
    ///
    /// - Parameters:
    ///   - batchSize: pairs per scorer batch.
    ///   - computeUnit: the unit the Core AI seam loads on, falling back in
    ///     the order neural-engine, gpu, cpu (the estate's
    ///     `encoder.compute_unit` or `encoder.bulk_compute_unit`); the engine
    ///     by default.
    public static func make(
        profile: CrossEncoderProfile,
        modelDirectory: URL,
        batchSize: Int = ProviderPairScorer.defaultBatchSize,
        runtimeAccounting: RuntimeModelAccountingContext? = nil,
        computeUnit: ComputePlacement.Unit = .neuralEngine
    ) async throws -> any PairScorer {
        try await _make(profile: profile, modelDirectory: modelDirectory,
                        batchSize: batchSize, computeUnit: computeUnit, makeInference: nil,
                        runtimeAccounting: runtimeAccounting)
    }

    // MARK: - Implementation

    static func _make(
        profile: CrossEncoderProfile,
        modelDirectory: URL,
        batchSize: Int,
        computeUnit: ComputePlacement.Unit,
        makeInference: ((URL, WordPieceTokenizer, ComputePlacement.Unit) throws -> any PairInference)?,
        runtimeAccounting: RuntimeModelAccountingContext?
    ) async throws -> any PairScorer {
        // Two constructors, one clamp path. Each constructor yields the initial
        // inference plus a rebuild closure that produces the same inference over
        // a tokenizer with a different `maxTokens`; everything after that is
        // shared, so the clamp is computed and applied in exactly one place.
        let initial: any PairInference
        let rebuild: (Int) async throws -> any PairInference
        var allocation: RuntimeModelAllocationLease? = nil
        if let inject = makeInference {
            // Injected constructor: the inference brings its own tokenizer, so
            // the directory and vocabulary guards apply only to the Core AI path
            // below. The seam takes precedence over the resolver.
            let minimal = ["[PAD]", "[UNK]", "[CLS]", "[SEP]"]
            let probe = { (maxTokens: Int) throws -> any PairInference in
                try inject(modelDirectory,
                           try WordPieceTokenizer(vocabularyLines: minimal,
                                                  vocabID: profile.modelID,
                                                  maxTokens: maxTokens),
                           computeUnit)
            }
            initial = try probe(profile.maxSequence)
            rebuild = { try probe($0) }
        } else {
            // Production path (ADR-029): the Core AI seam over the two assets,
            // `<artifactName>-embed.aimodel` and `<artifactName>-encode.aimodel`.
            // `fixedLength` is the assets' longest shape (the export's 512,
            // the profile's maximum), so the clamp below fires only for an
            // asset exported shorter than the profile.
            let vocabURL = try verifiedVocabulary(modelDirectory: modelDirectory, profile: profile)
            allocation = try await runtimeAccounting?.reserve(
                modelID: profile.modelID, modelDirectory: modelDirectory)
            do {
                initial = try await CoreAIPairInference(
                    modelDirectory: modelDirectory, profile: profile,
                    tokenizer: try buildTokenizer(vocabURL: vocabURL, profile: profile, fixedLength: nil),
                    computeUnit: computeUnit)
                rebuild = { maxTokens in
                    try await CoreAIPairInference(
                        modelDirectory: modelDirectory, profile: profile,
                        tokenizer: try buildTokenizer(vocabURL: vocabURL, profile: profile, fixedLength: maxTokens),
                        computeUnit: computeUnit)
                }
            } catch {
                await allocation?.release()
                throw error
            }
        }
        // The one clamp: the model's position limit caps the profile's nominal
        // pair budget. The clamp test asserts the clamped value; without this
        // branch every scorer would stay at `profile.maxSequence`.
        let effectiveMax = initial.fixedLength.map { min(profile.maxSequence, $0) } ?? profile.maxSequence
        let inference = effectiveMax < profile.maxSequence ? try await rebuild(effectiveMax) : initial
        let scorer = ProviderPairScorer(profile: profile, inference: inference, batchSize: batchSize)
        guard let allocation else { return scorer }
        return RuntimeAccountedPairScorer(scorer, allocation: allocation)
    }

    /// The directory and vocabulary guards of the production path: the model
    /// directory must exist and its `vocab.txt` must hash to the profile's
    /// `tokenizerHash`; returns the vocabulary URL.
    private static func verifiedVocabulary(modelDirectory: URL, profile: CrossEncoderProfile) throws -> URL {
        let vocabURL = modelDirectory.appendingPathComponent(SpanEncoderFactory.vocabularyFileName)
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: modelDirectory.path, isDirectory: &isDirectory),
              isDirectory.boolValue else {
            throw EncoderError.modelUnavailable("\(modelDirectory.path): no such directory")
        }
        guard let vocabData = FileManager.default.contents(atPath: vocabURL.path) else {
            throw EncoderError.modelUnavailable("\(vocabURL.path): missing")
        }
        let actual = SpanEncoderFactory.hexDigest(of: vocabData)
        guard actual == profile.tokenizerHash else {
            throw EncoderError.tokenizerMismatch(expected: profile.tokenizerHash, actual: actual)
        }
        return vocabURL
    }

    private static func buildTokenizer(
        vocabURL: URL, profile: CrossEncoderProfile, fixedLength: Int?
    ) throws -> WordPieceTokenizer {
        let maxTokens = fixedLength ?? profile.maxSequence
        do {
            return try WordPieceTokenizer(contentsOf: vocabURL, vocabID: profile.modelID, maxTokens: maxTokens)
        } catch {
            throw EncoderError.loadFailed("\(vocabURL.path): \(error)")
        }
    }
}

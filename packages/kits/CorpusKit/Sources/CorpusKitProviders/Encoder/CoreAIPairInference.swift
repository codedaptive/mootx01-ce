// CoreAIPairInference.swift
//
// The cross encoder's pair-logit seam on the Core AI framework (ADR-029 D2).
// Loads the two fp16 assets the bundling unit places beside `vocab.txt`
// (`CoreAITwoAssetNames`: `<artifact>-embed.aimodel` and
// `<artifact>-encode.aimodel`), each through `CoreAIEntrypointModel` (the
// Neural Engine load policy), and scores ONE chunk of pairs per inference on
// the smallest `InferenceShape` of the ladder that holds it, chaining the
// two: `embed_r<B>_l<L>` takes the ids' Float16 digit planes `input_hi` and
// `input_lo` and the Float16 `token_type_ids`, all `[B, L]`, to Float16
// `embeddings` `[B, 384, 1, L]`; `encode_r<B>_l<L>` takes those and the
// Float16 `attention_mask` `[B, L]` to Float16 `logits` `[B]`, read as
// `Float` with the padded rows dropped. The pairs are sorted by token count
// and cut into chunks by the ladder's plan, and every logit is written back
// to its span's index. The assets are exported with the classifier's own
// pooler and head inside encode and the pad masked with a finite -1e4, by
// `tools/encoder-models/export-coreai.py --kind cross-encoder`.
//
// The batch unit is the chunk `ProviderPairScorer` hands over (`batchSize`
// pairs); the plan splits it onto the shapes. `fixedLength` reports the
// ladder's longest shape (the export's 512, the profile's `maxSequence`) so
// the factory clamps the tokenizer to the assets should an export ever be
// shorter.

import Foundation
import CoreAI
import CorpusKit

/// Core AI-backed pair-logit inference over text pairs.
public final class CoreAIPairInference: PairInference, @unchecked Sendable {

    /// The input and output names the export fixes.
    static let inputHiName = "input_hi"
    static let inputLoName = "input_lo"
    static let tokenTypeIDsName = "token_type_ids"
    static let embeddingsName = "embeddings"
    static let attentionMaskName = "attention_mask"
    static let logitsName = "logits"

    public let backend = "coreai"
    /// The ladder's longest shape: the export's 512 today, equal to the
    /// profile's `maxSequence`, so the factory's clamp does not fire.
    public var fixedLength: Int? { ladder.maxLength }

    let embed: CoreAIEntrypointModel
    let encode: CoreAIEntrypointModel
    /// The shapes both assets carry (the embed asset's ladder).
    let ladder: ShapeLadder
    /// The pair tokenizer, `maxTokens` = the profile's `maxSequence`.
    public let tokenizer: WordPieceTokenizer
    private let modelID: String

    /// Load `<artifactName>-embed.aimodel` and `<artifactName>-encode.aimodel`
    /// from `modelDirectory` on `computeUnit` (see `CoreAIEntrypointModel` for
    /// the engine retry and the reported fallback in the order neural-engine,
    /// gpu, cpu). The caller always names the unit; the factories default it
    /// to the engine.
    public init(modelDirectory: URL, profile: CrossEncoderProfile, tokenizer: WordPieceTokenizer,
                computeUnit: ComputePlacement.Unit) async throws {
        let assets = try CoreAITwoAssetNames(artifactName: profile.artifactName).locate(in: modelDirectory)
        let models = try await CoreAIEntrypointModel.load(
            [CoreAIEntrypointAsset(url: assets.embed, functionPrefix: CoreAITwoAssetNames.embedFunctionPrefix,
                                   inputNames: [Self.inputHiName, Self.inputLoName, Self.tokenTypeIDsName],
                                   outputName: Self.embeddingsName),
             CoreAIEntrypointAsset(url: assets.encode, functionPrefix: CoreAITwoAssetNames.encodeFunctionPrefix,
                                   inputNames: [Self.embeddingsName, Self.attentionMaskName], outputName: Self.logitsName)],
            modelID: profile.modelID, computeUnit: computeUnit)
        (self.embed, self.encode) = (models[0], models[1])
        self.ladder = try Self.matchedShapes(embed: embed.ladder, encode: encode.ladder)
        self.tokenizer = tokenizer
        self.modelID = profile.modelID
    }

    /// The embed ladder, when the encode ladder carries the same shapes: a
    /// planned shape must have an entrypoint in both assets.
    ///
    /// - Throws: `EncoderError.loadFailed` naming both shape lists otherwise.
    static func matchedShapes(embed: ShapeLadder, encode: ShapeLadder) throws -> ShapeLadder {
        guard embed.shapes == encode.shapes else {
            throw EncoderError.loadFailed(
                "the embed asset's shapes \(embed.shapes) differ from the encode asset's \(encode.shapes)")
        }
        return embed
    }

    public var deadReason: String? { embed.gate.deadReason ?? encode.gate.deadReason }

    public func computePlacement() async -> ComputePlacement? {
        let embedPlacement = await embed.computePlacement()
        return embedPlacement.fallbackReason != nil ? embedPlacement : await encode.computePlacement()
    }

    /// Re-attempt the Neural Engine for each asset that asked for it and is
    /// on a fallback (`CoreAIEntrypointActor.reattemptEngine`).
    public func reattemptEngine() async {
        await embed.reattemptEngine()
        await encode.reattemptEngine()
    }

    public func logits(query: String, spans: [String]) async throws -> [Float] {
        let pairs = spans.map { tokenizer.tokenizePair(query, $0) }
        return try await ladder.runPlanned(pairs, tokenCount: { $0.ids.count }) { chunk, shape in
            try await logits(for: Self.batchInputs(pairs: chunk, shape: shape, padTokenID: tokenizer.padTokenID))
        }
    }

    /// One chunk through embed then encode on its shape's entrypoints: read
    /// the `[B]` logits back and keep the real rows'.
    func logits(for batch: BatchInputs) async throws -> [Float] {
        let embedded = try await embed.run(
            shape: batch.shape,
            inputs: [Self.inputHiName: .float16(batch.hi), Self.inputLoName: .float16(batch.lo),
                     Self.tokenTypeIDsName: .float16(batch.types)])
        guard embedded.shape.first == batch.shape.rows, embedded.shape.last == batch.shape.length else {
            throw EncoderError.inferenceFailed(
                "\(modelID): '\(Self.embeddingsName)' is \(embedded.shape) for shape \(batch.shape)")
        }
        // The embeddings come back fp16 -> Float; Float -> fp16 is exact, so the pass-through loses nothing.
        let logits = try await encode.run(
            shape: batch.shape,
            inputs: [Self.embeddingsName: .float16Tensor(embedded.values.map { Float16($0) }, shape: embedded.shape),
                     Self.attentionMaskName: .float16(batch.mask)])
        guard logits.shape.count == 1, logits.values.count == batch.shape.rows else {
            throw EncoderError.inferenceFailed(
                "\(modelID): '\(Self.logitsName)' is \(logits.shape) for \(batch.shape.rows) rows")
        }
        return Array(logits.values.prefix(batch.rows))
    }
}

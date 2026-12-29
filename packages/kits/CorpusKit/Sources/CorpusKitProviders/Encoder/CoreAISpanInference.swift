import Foundation
import CorpusKit

import CoreAI

/// Core AI-backed pooled inference over a batch of texts.
public final class CoreAISpanInference: SpanInference, @unchecked Sendable {

    static let inputIDsName = "input_ids"
    static let inputHiName = "input_hi"
    static let inputLoName = "input_lo"
    static let embeddingsName = "embeddings"
    static let attentionMaskName = "attention_mask"
    static let pooledName = "pooled"

    enum Models {
        case oneAsset(CoreAIEntrypointModel)
        case twoAsset(embed: CoreAIEntrypointModel, encode: CoreAIEntrypointModel)
    }

    let models: Models
    let ladder: ShapeLadder
    private let tokenizer: any Tokenizer
    let dim: Int
    let modelID: String

    public init(modelDirectory: URL, spec: EncoderModelSpec, tokenizer: any Tokenizer,
                computeUnit: ComputePlacement.Unit) async throws {
        switch try SpanAssetForm.locate(in: modelDirectory, artifactName: spanArtifactName(for: spec.modelID)) {
        case .oneAsset(let assetURL):
            let models = try await CoreAIEntrypointModel.load(
                [CoreAIEntrypointAsset(url: assetURL, functionPrefix: "",
                                       inputNames: [Self.inputIDsName, Self.attentionMaskName], outputName: Self.pooledName)],
                modelID: spec.modelID, computeUnit: computeUnit)
            self.models = .oneAsset(models[0])
            self.ladder = models[0].ladder
        case .twoAsset(let embedURL, let encodeURL):
            let models = try await CoreAIEntrypointModel.load(
                [CoreAIEntrypointAsset(url: embedURL, functionPrefix: CoreAITwoAssetNames.embedFunctionPrefix,
                                       inputNames: [Self.inputHiName, Self.inputLoName], outputName: Self.embeddingsName),
                 CoreAIEntrypointAsset(url: encodeURL, functionPrefix: CoreAITwoAssetNames.encodeFunctionPrefix,
                                       inputNames: [Self.embeddingsName, Self.attentionMaskName], outputName: Self.pooledName)],
                modelID: spec.modelID, computeUnit: computeUnit)
            self.models = .twoAsset(embed: models[0], encode: models[1])
            self.ladder = try CoreAIPairInference.matchedShapes(embed: models[0].ladder, encode: models[1].ladder)
        }
        self.tokenizer = tokenizer
        self.dim = spec.dim
        self.modelID = spec.modelID
    }

    public var deadReason: String? {
        switch models {
        case .oneAsset(let model):
            model.gate.deadReason
        case .twoAsset(let embed, let encode):
            embed.gate.deadReason ?? encode.gate.deadReason
        }
    }

    public func computePlacement() async -> ComputePlacement? {
        switch models {
        case .oneAsset(let model):
            return await model.computePlacement()
        case .twoAsset(let embed, let encode):
            let embedPlacement = await embed.computePlacement()
            return embedPlacement.fallbackReason != nil ? embedPlacement : await encode.computePlacement()
        }
    }

    public func reattemptEngine() async {
        switch models {
        case .oneAsset(let model):
            await model.reattemptEngine()
        case .twoAsset(let embed, let encode):
            await embed.reattemptEngine()
            await encode.reattemptEngine()
        }
    }

    public func pooledBatch(_ texts: [String]) async throws -> [[Float]] {
        var out = [[Float]](repeating: [], count: texts.count)
        var live: [(index: Int, tokens: [Int32])] = []
        for (index, text) in texts.enumerated() where !text.isEmpty {
            live.append((index, tokenizer.tokenize(text)))
        }
        let vectors = try await ladder.runPlanned(live, tokenCount: { $0.tokens.count }) { chunk, shape in
            try await pooled(tokenLists: chunk.map(\.tokens), shape: shape)
        }
        for (entry, vector) in zip(live, vectors) {
            out[entry.index] = vector
        }
        return out
    }

    private func pooled(tokenLists: [[Int32]], shape: InferenceShape) async throws -> [[Float]] {
        let padTokenID = tokenizer.padTokenID
        switch models {
        case .oneAsset(let model):
            let batch = Self.batchInputs(tokenLists: tokenLists, shape: shape, padTokenID: padTokenID)
            let pooled = try await model.run(
                shape: batch.shape,
                inputs: [Self.inputIDsName: .int16(batch.ids), Self.attentionMaskName: .float16(batch.mask)])
            return try realRows(of: pooled, rows: batch.rows, shape: batch.shape)
        case .twoAsset:
            return try await pooled(
                for: Self.hiLoBatchInputs(tokenLists: tokenLists, shape: shape, padTokenID: padTokenID))
        }
    }

    func realRows(of pooled: (values: [Float], shape: [Int]), rows: Int, shape: InferenceShape) throws -> [[Float]] {
        guard pooled.shape.count == 2, pooled.values.count == shape.rows * dim else {
            throw EncoderError.inferenceFailed(
                "\(modelID): '\(Self.pooledName)' is \(pooled.shape) for \(shape.rows) rows of \(dim)")
        }
        return (0..<rows).map { row in Array(pooled.values[(row * dim)..<((row + 1) * dim)]) }
    }
}

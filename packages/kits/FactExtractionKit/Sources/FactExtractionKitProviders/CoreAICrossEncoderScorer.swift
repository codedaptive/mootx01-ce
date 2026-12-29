#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import Foundation
import ModelRuntimeKitProviders

/// The Core AI form of a `cross-encoder-judge-v1` package's `model` asset: `embed_l<M>`
/// (`input_ids` int32 [1, M] → `embeddings` float16 [1, M, H]) and
/// `encode_l<M>` (`embeddings`, `attention_mask` float16 [1, M] → `p_true`
/// float32 [1], the softmax's entailment column computed inside the graph),
/// with M the package's `max_tokens`. The embed output is fed to encode as is.
/// The asset's load prefers the manifest's start chip (`FactJudgeStartChip`),
/// with the units below it on the compute ladder, and compiles once, on the
/// first call (a failed load is kept, `BonsaiModelLoad`).
struct CoreAICrossEncoderScorer: CrossEncoderPairScorer {
    private struct Loaded: Sendable {
        let model: AIModel
        let embed: InferenceFunction
        let encode: InferenceFunction
        let mask: NDArrayDescriptor
    }
    private let maxTokens: Int
    private let load: BonsaiModelLoad<Loaded>

    /// A scorer over the asset at `asset`, which must be built at `maxTokens`,
    /// its load preferring `unit`.
    init(asset: URL, maxTokens: Int, preferring unit: FactComputeUnit) {
        self.maxTokens = maxTokens
        load = BonsaiModelLoad {
            let (model, embed, encode) = try await CoreAIModelLoad.model(
                contentsOf: asset, preferring: unit.modelComputeUnit, name: "cross-encoder judge"
            ) { model -> (AIModel, InferenceFunction, InferenceFunction) in
                guard let embed = try model.loadFunction(named: "embed_l\(maxTokens)"),
                      let encode = try model.loadFunction(named: "encode_l\(maxTokens)") else {
                    throw Self.refusal(maxTokens: maxTokens)
                }
                return (model, embed, encode)
            }
            return try Self.loaded(model, embed: embed, encode: encode, maxTokens: maxTokens)
        }
    }

    private static func refusal(maxTokens: Int) -> FactExtractionError {
        .invalidRequest("cross-encoder judge asset is not embed_l\(maxTokens) input_ids -> embeddings, "
            + "encode_l\(maxTokens) embeddings, attention_mask -> p_true")
    }

    private static func loaded(_ model: AIModel, embed: InferenceFunction, encode: InferenceFunction,
                               maxTokens: Int) throws -> Loaded {
        guard Set(embed.descriptor.inputNames) == ["input_ids"],
              Set(encode.descriptor.inputNames) == ["embeddings", "attention_mask"],
              case .ndArray(let ids)? = embed.descriptor.inputDescriptor(of: "input_ids"),
              ids.shape == [1, maxTokens], ids.scalarType == .int32,
              case .ndArray(let embedded)? = embed.descriptor.outputDescriptor(of: "embeddings"),
              embedded.shape.count == 3, embedded.shape[0] == 1, embedded.shape[1] == maxTokens, embedded.shape[2] > 0,
              embedded.scalarType == .float16,
              case .ndArray(let embeddings)? = encode.descriptor.inputDescriptor(of: "embeddings"), embeddings == embedded,
              case .ndArray(let mask)? = encode.descriptor.inputDescriptor(of: "attention_mask"),
              mask.shape == [1, maxTokens], mask.scalarType == .float16,
              case .ndArray(let p)? = encode.descriptor.outputDescriptor(of: "p_true"), p.shape == [1], p.scalarType == .float32 else {
            throw refusal(maxTokens: maxTokens)
        }
        return Loaded(model: model, embed: embed, encode: encode, mask: mask)
    }

    /// The asset's P(true) for one padded pair.
    ///
    /// - Throws: the load's errors; `FactExtractionError.inferenceFailed` when
    ///   an output is missing or `p_true` is not one float32.
    func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double {
        let loaded = try await load.value()
        var mask = NDArray(descriptor: loaded.mask)
        let view = mask.mutableView(as: Float16.self)
        view.withUnsafeMutablePointer { pointer, _, strides in
            for (column, value) in attentionMask.enumerated() { pointer[column * strides[1]] = Float16(value) }
        }
        let ids = NDArray(scalars: inputIDs, shape: [1, maxTokens])
        await CoreAIExecutionGate.shared.acquire()
        defer { CoreAIExecutionGate.shared.release() }
        var embedded = try await loaded.embed.run(inputs: ["input_ids": ids])
        guard let embeddings = embedded.remove("embeddings")?.ndArray else {
            throw FactExtractionError.inferenceFailed("cross-encoder judge embed returned no embeddings")
        }
        var encoded = try await loaded.encode.run(inputs: ["embeddings": embeddings, "attention_mask": mask])
        guard let array = encoded.remove("p_true")?.ndArray, array.scalarType == .float32,
              let values = array.view(as: Float.self).contiguousElements, values.count == 1 else {
            throw FactExtractionError.inferenceFailed("cross-encoder judge output is not one p_true")
        }
        return Double(values[0])
    }
}
#endif

#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import Foundation
import ModelRuntimeKitProviders

struct CoreAICrossEncoderV2Scorer: CrossEncoderPairScorer {
    private struct Rung: Sendable {
        let form: CrossEncoderV2IDForm
        let embed: InferenceFunction
        let encode: InferenceFunction
        let mask: NDArrayDescriptor
    }
    private struct Loaded: Sendable {
        let model: AIModel
        let rungs: [Int: Rung]
    }
    private let fields: CrossEncoderV2Manifest
    private let load: BonsaiModelLoad<Loaded>
    private static let signatureRefusal = FactExtractionError.invalidRequest(
        "cross-encoder judge asset is not embed_l<R> input_ids -> embeddings or embed_l<R> input_hi, input_lo -> embeddings, "
            + "encode_l<R> embeddings, attention_mask -> scores for each rung")

    /// A scorer over the asset at `asset`, built for the package's `fields`,
    /// its load preferring `unit`.
    ///
    /// The load throws `signatureRefusal` when the rungs' id forms differ.
    init(asset: URL, fields: CrossEncoderV2Manifest, preferring unit: FactComputeUnit) {
        self.fields = fields
        load = BonsaiModelLoad {
            let (model, functions) = try await CoreAIModelLoad.model(
                contentsOf: asset, preferring: unit.modelComputeUnit, name: "cross-encoder judge"
            ) { model -> (AIModel, [Int: (embed: InferenceFunction, encode: InferenceFunction)]) in
                var functions: [Int: (embed: InferenceFunction, encode: InferenceFunction)] = [:]
                for length in fields.rungs {
                    guard let embed = try model.loadFunction(named: "embed_l\(length)"),
                          let encode = try model.loadFunction(named: "encode_l\(length)") else {
                        throw Self.signatureRefusal
                    }
                    functions[length] = (embed, encode)
                }
                return (model, functions)
            }
            var rungs: [Int: Rung] = [:]
            for (length, pair) in functions {
                rungs[length] = try Self.rung(embed: pair.embed, encode: pair.encode, length: length,
                                              scoresColumns: fields.scoresColumns)
            }
            guard Set(rungs.values.map(\.form)).count == 1 else { throw Self.signatureRefusal }
            return Loaded(model: model, rungs: rungs)
        }
    }

    private static func rung(embed: InferenceFunction, encode: InferenceFunction, length: Int,
                             scoresColumns: Int) throws -> Rung {
        guard let form = CrossEncoderV2IDForm.detect(CoreAIFunctionDescriber.inputs(of: embed), length: length),
              Set(encode.descriptor.inputNames) == ["embeddings", "attention_mask"],
              case .ndArray(let embedded)? = embed.descriptor.outputDescriptor(of: "embeddings"),
              embedded.shape.count == 3, embedded.shape[0] == 1, embedded.shape[1] == length, embedded.shape[2] > 0,
              embedded.scalarType == .float16,
              case .ndArray(let embeddings)? = encode.descriptor.inputDescriptor(of: "embeddings"), embeddings == embedded,
              case .ndArray(let mask)? = encode.descriptor.inputDescriptor(of: "attention_mask"),
              mask.shape == [1, length], mask.scalarType == .float16,
              case .ndArray(let scores)? = encode.descriptor.outputDescriptor(of: "scores"),
              scores.shape == [1, scoresColumns], scores.scalarType == .float16 else {
            throw signatureRefusal
        }
        return Rung(form: form, embed: embed, encode: encode, mask: mask)
    }

    /// The embed inputs carrying `ids` in `form`.
    ///
    /// - Throws: `CrossEncoderV2IDForm.planes`'s error for an id outside the hi/lo range.
    private static func idArrays(_ ids: [Int32], form: CrossEncoderV2IDForm) throws -> [String: NDArray] {
        let shape = [1, ids.count]
        switch form {
        case .inputIDs:
            return ["input_ids": NDArray(scalars: ids, shape: shape)]
        case .hiLo:
            let planes = try CrossEncoderV2IDForm.planes(ids)
            return ["input_hi": NDArray(scalars: planes.hi, shape: shape), "input_lo": NDArray(scalars: planes.lo, shape: shape)]
        }
    }

    /// The asset's P(true) for one pair padded to a rung.
    ///
    /// - Throws: the load's errors; `FactExtractionError.inferenceFailed` when
    ///   the pair's length is not a rung, an id is outside the hi/lo form's
    ///   range on an fp16 asset, an output is missing or `scores` is not
    ///   `scores_columns` float16 values; `CrossEncoderJudgeMath.probability`'s.
    func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double {
        let loaded = try await load.value()
        guard let rung = loaded.rungs[inputIDs.count] else {
            throw FactExtractionError.inferenceFailed("cross-encoder judge pair length is not a rung")
        }
        var mask = NDArray(descriptor: rung.mask)
        let view = mask.mutableView(as: Float16.self)
        view.withUnsafeMutablePointer { pointer, _, strides in
            for (column, value) in attentionMask.enumerated() { pointer[column * strides[1]] = Float16(value) }
        }
        let ids = try Self.idArrays(inputIDs, form: rung.form)
        await CoreAIExecutionGate.shared.acquire()
        defer { CoreAIExecutionGate.shared.release() }
        var embedded = try await rung.embed.run(inputs: ids)
        guard let embeddings = embedded.remove("embeddings")?.ndArray else {
            throw FactExtractionError.inferenceFailed("cross-encoder judge embed returned no embeddings")
        }
        var encoded = try await rung.encode.run(inputs: ["embeddings": embeddings, "attention_mask": mask])
        guard let array = encoded.remove("scores")?.ndArray, array.scalarType == .float16,
              let values = array.view(as: Float16.self).contiguousElements, values.count == fields.scoresColumns else {
            throw FactExtractionError.inferenceFailed("cross-encoder judge output is not scores_columns scores")
        }
        let scores = (0..<values.count).map { Double(values[$0]) }
        return try CrossEncoderJudgeMath.probability(scores: scores, labels: fields.labels, supportIndex: fields.supportIndex)
    }
}
#endif

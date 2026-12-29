// Over 150 lines: a class's stored properties and its designated initializer cannot leave its declaration.
import FactExtractionKit
import Foundation
import ModelRuntimeKit

#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKitProviders

/// The Core AI NuExtract Tiny engine: stateful batch-one `prefill_b` /
/// `decode_b` functions over one key/value cache, and `extend_b` when the
/// asset has it, decoded greedily by `TinyGreedyDecoder`. The cache persists
/// between calls so a prompt that shares a token prefix with the previous one
/// (the per-entry prompts on one span, contract 2.0.0 C5 v2) continues from it
/// instead of prefilling again. The rest of the prompt goes through `extend_b`
/// in chunks of its E when the asset has it, else through `decode_b` one token
/// at a time; the engine checks for the function at load and there is no
/// setting. Outputs with and without reuse are measured equal, not guaranteed
/// (see `TinyGreedyDecoder`).
///
/// `decode_b`'s mask is `tinyStepMask`: positions `< position`. The slots
/// `extend_b` pads past a chunk's last real token are therefore never admitted
/// before `decode_b` (or the next chunk) overwrites them.
final class CoreAINuExtractEngine: @unchecked Sendable, TinyKeyValueSteps {
    let prefillFunction: InferenceFunction
    let decodeFunction: InferenceFunction
    /// `extend_b`, or nil when the asset has none (the shipped v11s asset).
    let extendFunction: InferenceFunction?
    /// E, `extend_b`'s fixed chunk length, read from its `input_ids` descriptor.
    let extendTokens: Int?
    let tokenizer: NuExtractQwenTokenizer
    let stopIDs: Set<Int32>
    let layers: Int
    let heads: Int
    let cacheLength: Int
    let headDimension: Int
    let cacheScalarType: NDArray.ScalarType
    let maximumNewTokens: Int
    let prefillTokens: Int
    /// The cache state every function reads and writes: one-element placeholders
    /// until the first prefill. `prefill` starts from fresh zeroed arrays, so a
    /// full prefill sees the same initial state whether or not reuse is on.
    var keyCache: NDArray
    var valueCache: NDArray
    let decoder: TinyGreedyDecoder

    /// - Parameters:
    ///   - reusesPrefix: keep the cache between calls and continue from a
    ///     shared token prefix. `false` prefills every prompt.
    ///   - extendsThroughExtendB: feed a reused prompt's rest through the
    ///     asset's `extend_b` when it has one. Product callers never pass it;
    ///     the real-model test passes `false` to time the `decode_b` feed on
    ///     the same asset.
    ///   - preferredUnit: the unit the load prefers (`fact_extraction.
    ///     extractor_unit`, the GPU by default); the compute ladder moves down
    ///     from it (`CoreAIModelLoad`).
    ///   - placements: the record the load's placement goes to.
    init(
        assetURL: URL,
        tokenizerURL: URL,
        maximumNewTokens: Int,
        prefillTokens givenPrefillTokens: Int?,
        reusesPrefix: Bool = true,
        extendsThroughExtendB: Bool = true,
        preferredUnit: FactComputeUnit = .gpu,
        placements: ModelPlacements = .shared
    ) async throws {
        let loadedTokenizer = try NuExtractQwenTokenizer(tokenizerJSON: tokenizerURL)
        tokenizer = loadedTokenizer
        stopIDs = tinyStopIDs(loadedTokenizer)
        self.maximumNewTokens = maximumNewTokens

        let (prefill, decode, extend) = try await CoreAIModelLoad.load(
            assetURL, name: "tiny", preferring: preferredUnit.modelComputeUnit, recordingIn: placements
        ) { rung -> (InferenceFunction, InferenceFunction, InferenceFunction?) in
            var options = rung
            options.expectFrequentReshapes = true
            let model = try await AIModel(contentsOf: assetURL, options: options)
            guard let prefill = try model.loadFunction(named: "prefill_b"),
                  let decode = try model.loadFunction(named: "decode_b") else {
                throw FactExtractionError.unavailable(
                    "NuExtract CoreAI asset lacks prefill_b/decode_b")
            }
            return (prefill, decode, extendsThroughExtendB ? try model.loadFunction(named: "extend_b") : nil)
        }
        guard case .ndArray(let decodeCache)? = decode.descriptor.stateDescriptor(of: "cache_k"),
              decodeCache.shape.count == 5,
              decodeCache.shape[1] == 1,
              case .ndArray(let prefillKey)? = prefill.descriptor.stateDescriptor(of: "cache_k"),
              case .ndArray(let prefillValue)? = prefill.descriptor.stateDescriptor(of: "cache_v"),
              prefillKey.shape == decodeCache.shape,
              prefillValue.shape == decodeCache.shape else {
            throw FactExtractionError.unavailable(
                "NuExtract CoreAI asset is not the stateful batch-one geometry")
        }
        guard maximumNewTokens < decodeCache.shape[3] - 1 else {
            throw FactExtractionError.invalidRequest(
                "NuExtract generation budget does not fit the model cache")
        }
        let staticPrefillShape: [Int]?
        if case .ndArray(let ids)? = prefill.descriptor.inputDescriptor(of: "input_ids"), !ids.hasDynamicShape {
            staticPrefillShape = ids.shape
        } else {
            staticPrefillShape = nil
        }
        let prefillTokens = NuExtractPrefillShape.resolve(receipt: givenPrefillTokens, inputShape: staticPrefillShape)
        guard prefillTokens > 0, prefillTokens <= decodeCache.shape[3] else {
            throw FactExtractionError.invalidRequest(
                "NuExtract export receipt prefill shape is outside the model cache")
        }
        if let extend {
            guard case .ndArray(let ids)? = extend.descriptor.inputDescriptor(of: "input_ids"),
                  !ids.hasDynamicShape, ids.shape.count == 2, ids.shape[0] == 1,
                  ids.shape[1] > 0, ids.shape[1] < decodeCache.shape[3], ids.scalarType == .int32,
                  case .ndArray(let mask)? = extend.descriptor.inputDescriptor(of: "attention_mask"),
                  mask.shape == [1, decodeCache.shape[3]], mask.scalarType == .int32,
                  case .ndArray(let start)? = extend.descriptor.inputDescriptor(of: "start"),
                  start.shape == [1], start.scalarType == .int32,
                  case .ndArray(let position)? = extend.descriptor.inputDescriptor(of: "position"),
                  position.shape == [1], position.scalarType == .int32,
                  case .ndArray(let extendLogits)? = extend.descriptor.outputDescriptor(of: "logits"),
                  case .ndArray(let decodeLogits)? = decode.descriptor.outputDescriptor(of: "logits"),
                  extendLogits.shape == decodeLogits.shape, extendLogits.scalarType == decodeLogits.scalarType,
                  case .ndArray(let extendKey)? = extend.descriptor.stateDescriptor(of: "cache_k"),
                  case .ndArray(let extendValue)? = extend.descriptor.stateDescriptor(of: "cache_v"),
                  extendKey.shape == decodeCache.shape, extendValue.shape == decodeCache.shape,
                  extendKey.scalarType == decodeCache.scalarType, extendValue.scalarType == decodeCache.scalarType else {
                throw FactExtractionError.unavailable(
                    "NuExtract CoreAI asset's extend_b is not the batch-one chunk geometry")
            }
            extendTokens = ids.shape[1]
        } else {
            extendTokens = nil
        }
        extendFunction = extend
        self.prefillTokens = prefillTokens
        prefillFunction = prefill
        decodeFunction = decode
        layers = decodeCache.shape[0]
        heads = decodeCache.shape[2]
        cacheLength = decodeCache.shape[3]
        headDimension = decodeCache.shape[4]
        cacheScalarType = decodeCache.scalarType
        // Placeholders: the first call always prefills, which allocates the real cache.
        keyCache = NDArray(shape: [1], scalarType: cacheScalarType)
        valueCache = NDArray(shape: [1], scalarType: cacheScalarType)
        decoder = TinyGreedyDecoder(reusesPrefix: reusesPrefix)
    }
}
#endif

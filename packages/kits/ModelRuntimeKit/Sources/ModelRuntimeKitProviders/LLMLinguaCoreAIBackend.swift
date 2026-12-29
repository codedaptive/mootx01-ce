// Kept whole past 150 lines: the public factory loads the file-private backend actor.
#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// Native BERT/XLM-R token classification over the pinned CoreAI exports.
/// The bounded structured channel carries keep probabilities; the scorer owns
/// tokenization, source offsets, full-window coverage and word aggregation.
///
/// A load asks Core AI for one unit: `options` when given (the fact chain's
/// compute ladder passes each rung's), otherwise the form's own preference
/// (`prefersNeuralEngine`). It does not retry or move to another unit; the
/// caller's ladder does (FACTEXTRACTIONKIT_SPEC § The compute ladder).
public struct LLMLinguaCoreAIBackendFactory: ModelRuntimeBackendFactory {
    public let modelURL: URL
    public let tokenizerURL: URL
    /// The Core AI options the load asks for; nil is the form's preference.
    public let options: SpecializationOptions?
    /// Stores `modelURL`, `tokenizerURL` and `options` as given. It reads no file and checks
    /// nothing: the package is validated, and the model loaded, in `load(descriptor:)`.
    public init(modelURL: URL, tokenizerURL: URL, options: SpecializationOptions? = nil) {
        self.modelURL = modelURL; self.tokenizerURL = tokenizerURL; self.options = options
    }

    /// Whether the export of `precision` prefers the Neural Engine (the fp16
    /// split) rather than the GPU (w8a16 and fp32, one graph); nil for a
    /// precision no form serves. The start of a caller's compute ladder.
    public static func prefersNeuralEngine(precision: String) -> Bool? {
        LLMLinguaAssetForm(precision: precision).map { $0 == .neuralEngineSplit }
    }
    /// Validates `descriptor`, its identity first (`validateIdentity()`), and loads the LLMLingua-2
    /// Core AI export it names. Throws `RuntimeFailure.unsupportedPackage` unless the identity is
    /// valid, the architecture is `llmlingua2-mbert-coreai` or
    /// `llmlingua2-xlmr-coreai`, the precision is `w8a16`, `fp32` or `fp16`, the backend ABI is
    /// `coreai-llmlingua2-token-scores-v2`, and the package lists both the `token-scoring` and
    /// `structured-generation` task kinds. A package without a `cl100k_base.tiktoken` asset throws
    /// `RuntimeFailure.assetMismatch` unless its precision is `fp32`. The model, the tokenizer and any
    /// listed `vocab.txt` and budget asset go to `validateAssetCoverage(roots:)`, which throws
    /// `RuntimeFailure.assetMismatch` when a root is missing, or when a directory root holds a symbolic
    /// link or a regular file the descriptor does not list. The backend then makes one Core AI load on
    /// the `options` unit, or on the form's preferred unit when `options` is nil, and does not retry.
    /// Core AI load errors are thrown as they are. A missing `main` function (`w8a16`, `fp32`), or a
    /// missing `embed_l512` or `encode_l512` function (`fp16`), throws `RuntimeFailure.unavailableBackend`.
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        try descriptor.validateIdentity()
        guard ["llmlingua2-mbert-coreai", "llmlingua2-xlmr-coreai"].contains(descriptor.architecture),
              let form = LLMLinguaAssetForm(precision: descriptor.precision),
              descriptor.backendABI == "coreai-llmlingua2-token-scores-v2",
              descriptor.supportedTaskKinds.contains("token-scoring"),
              descriptor.supportedTaskKinds.contains("structured-generation") else {
            throw RuntimeFailure.unsupportedPackage
        }
        var roots = [modelURL, tokenizerURL]
        if let vocabulary = descriptor.assets.first(where: { $0.name == "vocab.txt" }) {
            roots.append(URL(fileURLWithPath: vocabulary.path))
        }
        if let budget = descriptor.assets.first(where: { $0.name == "cl100k_base.tiktoken" }) {
            roots.append(URL(fileURLWithPath: budget.path))
        } else if descriptor.precision != "fp32" {
            // Product packages (w8a16, fp16) always carry the budget tokenizer;
            // only the fp32 reference export may omit it.
            throw RuntimeFailure.assetMismatch
        }
        try descriptor.validateAssetCoverage(roots: roots)
        return try await LLMLinguaCoreAIBackend(modelURL: modelURL, form: form, options: options,
            isXLM: descriptor.architecture == "llmlingua2-xlmr-coreai")
    }
}

private actor LLMLinguaCoreAIBackend: ModelRuntimeBackend {
    private enum Functions {
        case single(InferenceFunction)
        case split(embed: InferenceFunction, encode: InferenceFunction)
    }
    private var model: AIModel?
    private var functions: Functions?
    private let isXLM: Bool

    /// Loads the `form` export at `modelURL` with `options`, or, when nil, the
    /// form's preference: the GPU for the single graph, the Neural Engine for
    /// the split. One load on one unit; a failure is thrown as it is.
    init(modelURL: URL, form: LLMLinguaAssetForm, options: SpecializationOptions?, isXLM: Bool) async throws {
        self.isXLM = isXLM
        switch form {
        case .singleGraph:
            let loaded = try await AIModel(contentsOf: modelURL,
                options: options ?? SpecializationOptions(preferredComputeUnitKind: .gpu))
            guard let main = try loaded.loadFunction(named: "main") else {
                throw RuntimeFailure.unavailableBackend
            }
            model = loaded; functions = .single(main)
        case .neuralEngineSplit:
            let loaded = try await AIModel(contentsOf: modelURL,
                options: options ?? SpecializationOptions(preferredComputeUnitKind: .neuralEngine))
            guard let embed = try loaded.loadFunction(named: "embed_l512"),
                  let encode = try loaded.loadFunction(named: "encode_l512") else {
                throw RuntimeFailure.unavailableBackend
            }
            model = loaded; functions = .split(embed: embed, encode: encode)
        }
    }

    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.unsupportedPackage
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        guard let functions,
              let input = try JSONSerialization.jsonObject(with: request.renderedInput) as? [String: Any] else {
            throw RuntimeFailure.inferenceFailed
        }
        let window = try LLMLinguaWindow(input: input, isXLM: isXLM)
        let shape = [1, LLMLinguaWindow.length]
        let scores: [Double]
        switch functions {
        case .single(let main):
            var result = try await main.run(inputs: [
                "input_ids": NDArray(scalars: window.paddedIDs, shape: shape),
                "attention_mask": NDArray(scalars: window.mask(Int32.self), shape: shape),
                "token_type_ids": NDArray(scalars: [Int32](repeating: 0, count: LLMLinguaWindow.length), shape: shape)])
            guard let logits = result.remove("logits")?.ndArray,
                  let values = logits.view(as: Float.self).contiguousElements else {
                throw RuntimeFailure.inferenceFailed
            }
            // Span is a borrowed view, not a Collection: copy its scalars by index.
            var copied: [Float] = []
            copied.reserveCapacity(values.count)
            for index in 0..<values.count { copied.append(values[index]) }
            scores = try llmlinguaKeepScores(logits: copied, count: window.active.count)
        case .split(let embed, let encode):
            // The engine refuses Int32 inputs, so the ids go in as Float16 hi/lo digit planes.
            let planes = try TokenIDSplit.hiLo.float16Planes(window.paddedIDs.map(Int.init))
            var embedded = try await embed.run(inputs: [
                "input_hi": NDArray(scalars: planes[0], shape: shape),
                "input_lo": NDArray(scalars: planes[1], shape: shape)])
            guard let embeddings = embedded.remove("embeddings")?.ndArray else {
                throw RuntimeFailure.inferenceFailed
            }
            var encoded = try await encode.run(inputs: [
                "embeddings": embeddings,
                "attention_mask": NDArray(scalars: window.mask(Float16.self), shape: shape)])
            guard let keepLogits = encoded.remove("keep_logit")?.ndArray, keepLogits.scalarType == .float16,
                  let values = keepLogits.view(as: Float16.self).contiguousElements else {
                throw RuntimeFailure.inferenceFailed
            }
            var copied: [Float16] = []
            copied.reserveCapacity(values.count)
            for index in 0..<values.count { copied.append(values[index]) }
            scores = try llmlinguaKeepScores(keepLogits: copied, count: window.active.count)
        }
        let bytes = try JSONSerialization.data(withJSONObject: ["scores": scores], options: [.sortedKeys])
        return RuntimeGeneration(bytes: bytes, stopReason: "token-scores",
            inputTokens: window.active.count, outputTokens: window.active.count)
    }
    // A no-op: this backend keeps no per-request task or run handle, so it cannot stop a run already in flight.
    // The manager records cancellation and removes queued work. It rejects a successful backend result
    // with `cancelled` if marked; backend `RuntimeFailure` errors pass through unchanged.
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async { functions = nil; model = nil }
}
#endif

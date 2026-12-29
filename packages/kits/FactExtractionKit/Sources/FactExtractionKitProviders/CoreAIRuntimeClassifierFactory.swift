import FactExtractionKit
import Foundation
import ModelRuntimeKit

#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKitProviders

public struct CoreAIRuntimeClassifierFactory: ModelRuntimeBackendFactory {
    /// The unit a member's engine graph prefers unless the factory names one.
    static let preferredUnit: FactComputeUnit = .neuralEngine

    public let modelURL: URL
    public let tokenizerURL: URL
    public let computeUnit: FactComputeUnit?
    public init(modelURL: URL, tokenizerURL: URL, computeUnit: FactComputeUnit? = nil) {
        self.modelURL = modelURL; self.tokenizerURL = tokenizerURL; self.computeUnit = computeUnit
    }

    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard descriptor.supportedTaskKinds.contains("classification"),
              descriptor.architecture == "gliclass-coreai",
              let member = descriptor.assets.first(where: { $0.name == GliclassMemberManifest.fileName }) else {
            throw RuntimeFailure.unsupportedPackage
        }
        do {
            try descriptor.validateAssetCoverage(roots: [modelURL, tokenizerURL, URL(fileURLWithPath: member.path)])
        } catch let failure as RuntimeFailure {
            throw failure
        } catch {
            throw RuntimeFailure.assetMismatch
        }
        let manifest = try GliclassMemberManifest.forPackage(descriptor, runtime: "gliclass-coreai")
        let encoder = try GliclassPromptEncoder(tokenizerURL: tokenizerURL)
        return GliclassRuntimeBackend(encoder: encoder, shape: manifest.shape, textFeatures: manifest.textFeatures,
            scorer: try await CoreAIGliclassWindowScorer(modelURL: modelURL, shape: manifest.shape,
                textFeatures: manifest.textFeatures, pad: encoder.tokens.pad,
                unit: (computeUnit ?? Self.preferredUnit).modelComputeUnit))
    }
}

actor CoreAIGliclassWindowScorer: GliclassWindowScorer {
    private var model: AIModel?
    private var functions: (embed: InferenceFunction, encode: InferenceFunction)?
    private let shape: GliclassRuntimeShape
    private let textFeatures: Bool
    private let pad: Int32
    private let form: GliclassWindowInputs.EmbedForm
    init(modelURL: URL, shape: GliclassRuntimeShape, textFeatures: Bool, pad: Int32, unit: ModelComputeUnit) async throws {
        self.shape = shape; self.textFeatures = textFeatures; self.pad = pad
        let (loaded, embed, encode) = try await CoreAIModelLoad.model(contentsOf: modelURL, preferring: unit,
            name: "gliclass finder member \(modelURL.deletingLastPathComponent().lastPathComponent)"
        ) { model -> (AIModel, InferenceFunction, InferenceFunction) in
            guard let embed = try model.loadFunction(named: "embed_l\(shape.sequenceLength)"),
                  let encode = try model.loadFunction(named: "encode_l\(shape.sequenceLength)") else {
                throw RuntimeFailure.unavailableBackend
            }
            return (model, embed, encode)
        }
        form = try GliclassWindowInputs.EmbedForm(inputs: CoreAIFunctionDescriber.inputs(of: embed), length: shape.sequenceLength)
        guard let hidden = CoreAIFunctionDescriber.outputs(of: embed)["embeddings"]?.shape.last else { throw RuntimeFailure.assetMismatch }
        try GliclassEncodeInputs.check(CoreAIFunctionDescriber.inputs(of: encode), length: shape.sequenceLength, hidden: hidden,
                                       labelCapacity: shape.labelCapacity, textFeatures: textFeatures)
        functions = (embed, encode)
        model = loaded
    }
    func logits(for window: GliclassWindow) async throws -> [Float] {
        guard let functions else { throw RuntimeFailure.unavailableBackend }
        let inputs = try GliclassWindowInputs(window: window, shape: shape, pad: pad, textFeatures: textFeatures)
        let length = shape.sequenceLength, capacity = shape.labelCapacity
        let embedInputs = try inputs.embedInputs(form: form)
        await CoreAIExecutionGate.shared.acquire()
        defer { CoreAIExecutionGate.shared.release() }
        var embedded = try await functions.embed.run(inputs: embedInputs)
        guard let embeddings = embedded.remove("embeddings")?.ndArray else { throw RuntimeFailure.inferenceFailed }
        var encodeInputs: [String: NDArray] = [
            "embeddings": embeddings,
            "attention_mask": NDArray(scalars: EngineOutput.mask(real: inputs.realTokens, length: length), shape: [1, length]),
            "label_pool": NDArray(scalars: inputs.pool.map(Float16.init), shape: [1, capacity, length])]
        if let textMask = inputs.textMask { encodeInputs["text_mask"] = NDArray(scalars: textMask, shape: [1, length]) }
        var encoded = try await functions.encode.run(inputs: encodeInputs)
        guard let logits = encoded.remove("logits")?.ndArray else { throw RuntimeFailure.inferenceFailed }
        return Array(try EngineOutput.leading(logits, count: capacity).prefix(window.labelSpans.count))
    }
    func unload() async { functions = nil; model = nil }
}
#endif

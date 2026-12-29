#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

/// Rust twin: `model_runtime_kit_providers::llmlingua_host_registration`.
public enum LLMLinguaHostRegistration {
    /// The LLMLingua-2 Core AI architectures.
    static let architectures: Set<String> = ["llmlingua2-mbert-coreai", "llmlingua2-xlmr-coreai"]

    static let precisions: Set<String> = ["fp16", "w8a16"]

    public static let registration = ModelBackendRegistration(
        name: "llmlingua2-coreai",
        matches: { architectures.contains($0.architecture) && precisions.contains($0.precision) },
        load: MootAIWire.backendLoader { descriptor, _ in try await loadBackend(descriptor) })

    public static func loadBackend(_ descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        try descriptor.validateIdentity()
        guard let engineForm = LLMLinguaCoreAIBackendFactory.prefersNeuralEngine(precision: descriptor.precision) else {
            throw RuntimeFailure.unsupportedPackage
        }
        let (model, tokenizer) = try descriptor.modelLocations()
        return try await CoreAIModelLoad.load(model, name: "llmlingua", preferring: engineForm ? .neuralEngine : .gpu) { options in
            try await LLMLinguaCoreAIBackendFactory(modelURL: model, tokenizerURL: tokenizer, options: options)
                .load(descriptor: descriptor)
        }
    }
}
#endif

#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

public enum LatticeClassifierRegistration {
    public static let fgzRegistration = registration(for: LatticeClassifierGraph.fgzArchitecture)

    private static func registration(for architecture: String) -> ModelBackendRegistration {
        ModelBackendRegistration(
            name: architecture,
            matches: { $0.architecture == architecture },
            load: MootAIWire.backendLoader { descriptor, _ in try await backend(descriptor) })
    }

    private static func backend(_ descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        let (model, tokenizer) = try descriptor.modelLocations()
        return try await LatticeClassifierFactory(modelURL: model, tokenizerURL: tokenizer,
            load: LatticeCoreAIModelLoad.onLadder()).load(descriptor: descriptor)
    }
}
#endif

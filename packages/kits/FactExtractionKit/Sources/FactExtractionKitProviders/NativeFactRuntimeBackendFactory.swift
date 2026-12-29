import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// One process manager can host both Tiny generation and GLiClass scoring.
/// The descriptor's immutable architecture chooses the native adapter.
public struct NativeFactRuntimeBackendFactory: ModelRuntimeBackendFactory {
    private let tiny: NuExtractRuntimeBackendFactory
    #if os(macOS) && canImport(CoreAI)
    private let classifier: CoreAIRuntimeClassifierFactory?
    #endif

    #if os(macOS) && canImport(CoreAI)
    public init(tiny: NuExtractRuntimeBackendFactory,
                classifier: CoreAIRuntimeClassifierFactory? = nil) {
        self.tiny = tiny; self.classifier = classifier
    }
    #else
    public init(tiny: NuExtractRuntimeBackendFactory) { self.tiny = tiny }
    #endif

    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        if descriptor.architecture == "gliclass-coreai" {
            #if os(macOS) && canImport(CoreAI)
            guard let classifier else { throw RuntimeFailure.unavailableBackend }
            return try await classifier.load(descriptor: descriptor)
            #else
            throw RuntimeFailure.unavailableBackend
            #endif
        }
        return try await tiny.load(descriptor: descriptor)
    }
}

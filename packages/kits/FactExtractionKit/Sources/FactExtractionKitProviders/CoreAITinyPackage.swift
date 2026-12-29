#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

public enum CoreAITinyPackage {
    public static let architecture = "nuextract-coreai-tiny"
    public static let backendABI = "coreai-nuextract-v3"
    public static let precisions: Set<String> = ["q8", "q4"]

    public static func validate(_ descriptor: ModelPackageDescriptor) throws {
        guard descriptor.architecture == architecture, descriptor.backendABI == backendABI,
              precisions.contains(descriptor.precision) else { throw RuntimeFailure.unsupportedPackage }
    }
}
#endif

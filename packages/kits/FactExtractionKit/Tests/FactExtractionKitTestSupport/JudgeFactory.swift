import FactExtractionKitProviders
import ModelRuntimeKit

public struct JudgeFactory: ModelRuntimeBackendFactory {
    public let registry: FactJudgeBackendRegistry
    public init(registry: FactJudgeBackendRegistry) { self.registry = registry }
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard let package = registry.package(for: descriptor.packageID) else { throw RuntimeFailure.unsupportedPackage }
        return FactJudgeRuntimeBackend(judge: try package.freshJudge())
    }
}

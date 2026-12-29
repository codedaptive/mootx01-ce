import ModelRuntimeKit

public struct PerPackageFactory: ModelRuntimeBackendFactory {
    public let backends: [String: any ModelRuntimeBackend]

    public init(backends: [String: any ModelRuntimeBackend]) {
        self.backends = backends
    }

    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard let backend = backends[descriptor.packageID] else { throw RuntimeFailure.unsupportedPackage }
        return backend
    }
}

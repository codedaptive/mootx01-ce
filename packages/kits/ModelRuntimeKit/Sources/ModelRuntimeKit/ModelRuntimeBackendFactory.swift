import Foundation

public protocol ModelRuntimeBackendFactory: Sendable {
    /// Creates a backend for `descriptor`. `ModelRuntimeManager.session(packageID:reservation:)`
    /// validates identity and assets before loading and again after a successful load, and
    /// shares an in-progress load across concurrent sessions for the package. Through the
    /// manager, a thrown `RuntimeFailure` is rethrown unchanged; a `ModelEngineRefusal` becomes
    /// `resourceDenied`; any other load error becomes `unavailableBackend`. Direct callers do not receive these manager guarantees.
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend
}

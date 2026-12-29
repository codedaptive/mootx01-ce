import Foundation

extension ModelHostLoaders {
    /// Add `registration`; `backendLoader(for:)` uses it for a package only it matches.
    public mutating func register(_ registration: ModelBackendRegistration) {
        backendRegistrations.append(registration)
    }

    /// Add `operation`, tried in the order registered.
    public mutating func register(_ operation: MootAIOperation) {
        operations.append(operation)
    }

    /// The loader of `descriptor`'s package: the one registration that
    /// matches it, else `backends` when none does. Two or more matches give
    /// nil, so the package is not hosted: no model is served by two loaders
    /// (MODELRUNTIMEKIT_SPEC § The model worker program).
    /// Rust twin: `ModelHostLoaders::backend_loader_for`.
    public func backendLoader(for descriptor: ModelPackageDescriptor) -> BackendLoader? {
        let matched = backendRegistrations.filter { $0.matches(descriptor) }
        switch matched.count {
        case 0: return backends
        case 1: return matched[0].load
        default: return nil
        }
    }

    /// The first registered operation that serves `request`; nil when none does.
    /// Rust twin: `ModelHostLoaders::operation_for`.
    public func operation(for request: MootAIProtocol.Request) -> MootAIOperation? {
        operations.first { $0.serves(request) }
    }
}

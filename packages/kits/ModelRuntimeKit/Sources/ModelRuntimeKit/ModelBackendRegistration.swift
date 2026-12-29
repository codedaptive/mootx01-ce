import Foundation

/// One kit's loader for the runtime packages it owns: `matches` picks its
/// packages, `load` builds them. A `ModelHost` loads a package through the one
/// registration that matches it (`ModelHostLoaders.backendLoader(for:)`).
/// Rust twin: `model_runtime_kit::BackendRegistration`.
public struct ModelBackendRegistration: Sendable {
    /// The registration's name, for diagnostics (`llmlingua2-coreai`, `fact-judge`).
    public let name: String
    /// Whether this registration loads `descriptor`'s package.
    public let matches: @Sendable (ModelPackageDescriptor) -> Bool
    /// Loads a matched package.
    public let load: ModelHostLoaders.BackendLoader

    /// A registration named `name` that loads, through `load`, the packages
    /// `matches` accepts.
    public init(name: String, matches: @escaping @Sendable (ModelPackageDescriptor) -> Bool,
                load: @escaping ModelHostLoaders.BackendLoader) {
        self.name = name
        self.matches = matches
        self.load = load
    }
}

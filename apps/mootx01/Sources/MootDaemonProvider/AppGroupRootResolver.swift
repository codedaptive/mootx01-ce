import Foundation

/// The production resolver: asks the OS for the App Group container.
public struct AppGroupRootResolver: ProviderRootResolving {
    public init() {}

    /// Resolve via `FileManager.containerURL(forSecurityApplicationGroupIdentifier:)`.
    public func containerURL(forSecurityApplicationGroupIdentifier groupIdentifier: String) -> URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: groupIdentifier)
    }
}

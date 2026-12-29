import Foundation

/// Resolves the App Group container. Production: `FileManager`'s
/// `containerURL(forSecurityApplicationGroupIdentifier:)` — the ONLY
/// authorized source of the provider root. Injected so
/// tests can point the substrate at scratch roots without weakening the rule that
/// this resolver is the only source of the provider root.
public protocol ProviderRootResolving: Sendable {
    /// The container URL for `groupIdentifier`, or `nil` when unresolvable.
    func containerURL(forSecurityApplicationGroupIdentifier groupIdentifier: String) -> URL?
}

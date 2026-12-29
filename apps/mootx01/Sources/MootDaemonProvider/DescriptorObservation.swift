import Foundation

/// The published descriptor, as observed.
public enum DescriptorObservation: Sendable, Equatable {
    case absent
    /// A record is present for `instance`, with its authentication result.
    case present(instance: UUID, authentication: AuthenticationObservation)
}

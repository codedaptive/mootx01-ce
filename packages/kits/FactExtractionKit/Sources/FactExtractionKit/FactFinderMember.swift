import Foundation

/// A finder member's model kind. Each finder variant is one kind, and each of
/// its seed members runs that kind's runtime.
public enum FactFinderMember: String, Sendable, CaseIterable {
    case gliclass, arctic
}

import Foundation

/// Admission remains blocked until a future store proves all applicable purge.
public enum PurgeAdmissionStatus: Sendable, Hashable {
    case blocked
    case admitted
}

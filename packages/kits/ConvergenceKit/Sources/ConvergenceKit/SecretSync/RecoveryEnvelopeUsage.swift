import Foundation

/// Recovery use is statically restricted to explicit break-glass flows.
public enum RecoveryEnvelopeUsage: String, Sendable, Codable, Hashable {
    case breakGlassRecoveryOnly
}

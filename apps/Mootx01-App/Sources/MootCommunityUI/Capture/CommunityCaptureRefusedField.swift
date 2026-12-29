import Foundation

public enum CommunityCaptureRefusedField: String, Sendable, Equatable {
    case destination
    case sensitivity
    case exportEligibility = "export-eligibility"
    case lanEligibility = "lan-eligibility"
    case content
    case daemon

    /// Human name of the refused capture setting, e.g. "Export eligibility".
    /// The wire slug ("export-eligibility") never reaches the display layer
    /// (census R-C4).
    public var displayName: String {
        switch self {
        case .destination: String(localized: "Destination")
        case .sensitivity: String(localized: "Sensitivity")
        case .exportEligibility: String(localized: "Export eligibility")
        case .lanEligibility: String(localized: "LAN sharing eligibility")
        case .content: String(localized: "Content")
        case .daemon: String(localized: "Resident daemon")
        }
    }
}

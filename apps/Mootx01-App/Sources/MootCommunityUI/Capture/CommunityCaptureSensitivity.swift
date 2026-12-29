import Foundation

public enum CommunityCaptureSensitivity: String, Sendable, Equatable, CaseIterable, Identifiable {
    case normal
    case elevated
    case restricted
    case secret

    public var id: String { rawValue }

    /// Human display name for default-visible UI (picker rows, receipts).
    /// The wire vocabulary ("normal", "elevated", …) stays in the daemon
    /// contract; it never reaches a label (census R-C2/R-C3).
    public var displayName: String {
        switch self {
        case .normal: String(localized: "Normal sensitivity")
        case .elevated: String(localized: "Elevated sensitivity")
        case .restricted: String(localized: "Restricted sensitivity")
        case .secret: String(localized: "Secret sensitivity")
        }
    }

    /// VoiceOver reads the same human name the eye sees.
    public var accessibilityLabel: String { displayName }

    public var accessibilityConsequence: String {
        String(
            localized: "The resident daemon applies this sensitivity to the capture's canonical policy."
        )
    }
}

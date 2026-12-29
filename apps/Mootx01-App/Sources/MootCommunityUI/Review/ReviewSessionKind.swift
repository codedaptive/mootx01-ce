import Foundation

// MARK: - ReviewSessionKind

/// The three interactive review modes exposed by the complete review center.
///
/// `dashboard` (estate-wide summary) is surfaced through `ReviewModeStatus`
/// per-mode state, not as a runnable session kind — keeping the session
/// contract narrow and the daemon as the sole arbiter of review lifecycle.
public enum ReviewSessionKind: String, Sendable, Codable, CaseIterable, Identifiable,
    Hashable {
    case morning
    case endOfDay
    case weekly
    public var id: String { rawValue }

    /// Stable display key — resolved by the view layer via String(localized:).
    var displayKey: String {
        switch self {
        case .morning:  "review.kind.morning"
        case .endOfDay: "review.kind.end.of.day"
        case .weekly:   "review.kind.weekly"
        }
    }
}

import Foundation

// MARK: - ReviewKind

/// The four reviews. Raw values are stable wire identifiers — a rename here
/// breaks moot-mgr's JSON consumption, so they are treated as API.
public enum ReviewKind: String, Codable, Sendable, CaseIterable {
    /// The estate as it stands right now — no time window.
    case dashboard
    /// Today's context plus what is still open.
    case morning
    /// What changed, what was decided, what wants attention.
    case endOfDay
    /// The week's fading, drifted, contradicted, and retire-ready material.
    case weekly
}

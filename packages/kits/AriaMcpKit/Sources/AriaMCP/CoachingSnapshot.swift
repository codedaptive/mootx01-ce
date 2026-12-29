import Foundation

// MARK: - CoachingSnapshot

/// Immutable snapshot of per-session call counters, passed to `PeriodicCoach`
/// for deterministic block rendering.
public struct CoachingSnapshot: Sendable, Equatable {
    /// Total moot tool calls this session.
    public let totalCalls: Int
    /// Calls per tool name (canonical tool name → count).
    public let toolCounts: [String: Int]
    /// Bigram counts: "toolA→toolB" → how many times toolB immediately followed toolA.
    public let bigramCounts: [String: Int]
    /// Mode attribution counts: mode name → calls attributed to that mode.
    public let modeAttributionCounts: [String: Int]
}

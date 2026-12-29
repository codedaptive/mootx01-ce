// ReviewDashboard.swift
// Response model for moot_community_review_dashboard (CORE-05).

/// Response for moot_community_review_dashboard.
///
/// Contains exactly one ReviewMode per ReviewKind (three modes total).
/// The order is: morning, endOfDay, weekly (matching ReviewKind.allCases).
public struct ReviewDashboard: Sendable, Equatable {
    /// One mode per review kind, in canonical order: morning, endOfDay, weekly.
    public let modes: [ReviewMode]

    public init(modes: [ReviewMode]) {
        self.modes = modes
    }
}

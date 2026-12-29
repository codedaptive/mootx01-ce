// PersistedSession.swift
// One persisted review session in review-state.json (CORE-05).

/// Codable representation of one persisted review session.
///
/// Stored inside review-state.json under the key `<sessionID>@<unlock scope>`
/// (`CommunityReviewCoordinator.sidecarKey`).
struct PersistedSession: Codable, Sendable {
    /// Review kind as raw string.
    var kind: String
    /// ISO8601 timestamp when the session was generated.
    var generatedAt: String
    /// Estate fingerprint at generation time.
    var sourceEstateState: String
    /// Action IDs that have been applied (and not yet reversed).
    var appliedActionIDs: [String]
    /// Action IDs that were applied and then reversed.
    var reversedActionIDs: [String]
    /// Duplicate group IDs that have been resolved.
    var resolvedGroupIDs: [String]
    /// "notStarted" | "inProgress" | "completed"
    var completionState: String
    /// ISO8601 completion timestamp. Present iff completionState = "completed".
    var completedAt: String?
    /// Completion summary. Present iff completionState = "completed".
    var completionSummary: String?
}

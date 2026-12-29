import Foundation

// MARK: - ReviewSession

/// CONTRACT-04: The full state of a review session, as the daemon reports it.
///
/// Stable identity: a session's `id` is assigned by the daemon and survives
/// reconnect. If the user leaves and returns to an in-progress review, the
/// daemon returns the SAME session (same `id`, same `completionStatus`), not
/// a new one — enabling the canonical-status reconnect requirement.
public struct ReviewSession: Sendable, Identifiable, Equatable {
    /// Daemon-assigned stable identity.
    public let id: UUID
    public let kind: ReviewSessionKind
    /// When the daemon generated this session (injected — never a clock read).
    public let generatedAt: Date
    /// Opaque tag identifying the estate snapshot the session was built from.
    public let sourceEstateState: String
    /// Ordered sections in the daemon's supplied order.
    public let orderedSections: [ReviewSessionSection]
    /// Proposed actions (may be empty).
    public let proposedActions: [ReviewAction]
    /// Duplicate groups (may be empty).
    public let duplicateGroups: [DuplicateGroup]
    /// Daemon-reported completion status (inProgress, completed, or notStarted).
    public let completionStatus: ReviewSessionCompletionStatus
    /// Records outside the caller's unlock that the daemon counted but does
    /// not list (R-363); 0 when none.
    public let skippedCount: Int

    public init(
        id: UUID,
        kind: ReviewSessionKind,
        generatedAt: Date,
        sourceEstateState: String,
        orderedSections: [ReviewSessionSection],
        proposedActions: [ReviewAction],
        duplicateGroups: [DuplicateGroup],
        completionStatus: ReviewSessionCompletionStatus,
        skippedCount: Int = 0
    ) {
        self.id = id
        self.kind = kind
        self.generatedAt = generatedAt
        self.sourceEstateState = sourceEstateState
        self.orderedSections = orderedSections
        self.proposedActions = proposedActions
        self.duplicateGroups = duplicateGroups
        self.completionStatus = completionStatus
        self.skippedCount = skippedCount
    }
}

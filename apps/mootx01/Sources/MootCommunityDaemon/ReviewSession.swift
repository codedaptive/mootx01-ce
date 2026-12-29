// ReviewSession.swift
// A complete review session: sections, actions and duplicate groups (CORE-05).

import Foundation

/// A complete review session including sections, actions, and duplicate groups.
///
/// The session is generated deterministically from the estate state and now.
/// Equivalent estate input + equivalent now → byte-identical canonical session.
///
/// sourceEstateState is a fingerprint of the active drawers at session generation
/// time. It is used for staleness detection: if the estate changes after generation,
/// applying actions returns staleSession.
public struct ReviewSession: Sendable, Equatable {
    /// Deterministic UUID derived from kind + generatedAt + sourceEstateState.
    public let id: UUID
    /// The review kind that produced this session.
    public let kind: ReviewKind
    /// When this session was generated (the "now" value passed to the engine).
    public let generatedAt: Date
    /// Fingerprint of the active estate drawers at generation time.
    /// Format: "sha256:{16hexbytes}:{activeDrawerCount}". Used for staleness detection.
    public let sourceEstateState: String
    /// Review sections, each containing ordered items.
    public let sections: [ReviewSection]
    /// Proposed actions the caller may apply or reverse.
    public let actions: [ReviewAction]
    /// Groups of drawers identified as potential duplicates.
    public let duplicateGroups: [DuplicateGroup]
    /// Current completion status (updated dynamically from durable state).
    public let completionStatus: ReviewCompletionStatus

    public init(
        id: UUID,
        kind: ReviewKind,
        generatedAt: Date,
        sourceEstateState: String,
        sections: [ReviewSection],
        actions: [ReviewAction],
        duplicateGroups: [DuplicateGroup],
        completionStatus: ReviewCompletionStatus
    ) {
        self.id = id
        self.kind = kind
        self.generatedAt = generatedAt
        self.sourceEstateState = sourceEstateState
        self.sections = sections
        self.actions = actions
        self.duplicateGroups = duplicateGroups
        self.completionStatus = completionStatus
    }
}

// DuplicateGroup.swift
// A set of drawers identified as potential duplicates (CORE-05).

import Foundation

/// A set of drawers identified as potential duplicates.
///
/// reason explains why these records are considered related (same subject,
/// identical content, etc.). recordIDs lists the drawer ids that were
/// identified as duplicates. choices lists only valid daemon-owned
/// resolution options.
public struct DuplicateGroup: Sendable, Equatable, Codable {
    /// Deterministic UUID derived from session id + sorted recordIDs.
    public let id: UUID
    /// Non-empty explanation of why these records are related.
    public let reason: String
    /// Drawer ids that are considered duplicates (two or more).
    public let recordIDs: [UUID]
    /// Daemon-owned resolution choices for this group.
    public let choices: [DuplicateResolutionChoice]

    public init(id: UUID, reason: String, recordIDs: [UUID], choices: [DuplicateResolutionChoice]) {
        self.id = id
        self.reason = reason
        self.recordIDs = recordIDs
        self.choices = choices
    }
}

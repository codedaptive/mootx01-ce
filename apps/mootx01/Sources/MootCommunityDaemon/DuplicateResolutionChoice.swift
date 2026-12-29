// DuplicateResolutionChoice.swift
// A daemon-owned resolution choice for a duplicate group (CORE-05).

import Foundation

/// A daemon-owned resolution choice for a duplicate group.
///
/// Only choices the daemon can execute are listed here — choices requiring
/// external coordination (e.g., "ask the user") are not included. The id
/// is derived deterministically from the group id + description.
public struct DuplicateResolutionChoice: Sendable, Equatable, Codable {
    /// Deterministic UUID derived from group id + description.
    public let id: UUID
    /// Non-empty description of what this choice does.
    public let description: String

    public init(id: UUID, description: String) {
        self.id = id
        self.description = description
    }
}

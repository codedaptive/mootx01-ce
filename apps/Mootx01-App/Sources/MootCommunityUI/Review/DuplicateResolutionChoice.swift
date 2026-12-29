import Foundation

// MARK: - DuplicateResolutionChoice

/// One daemon-approved resolution option for a duplicate group.
/// Only daemon-approved choices may be submitted — the model never invents
/// its own resolution.
public struct DuplicateResolutionChoice: Sendable, Identifiable, Equatable {
    public let id: UUID
    /// Daemon-supplied description of what this choice does.
    public let description: String

    public init(id: UUID, description: String) {
        self.id = id
        self.description = description
    }
}

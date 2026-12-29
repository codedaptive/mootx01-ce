import Foundation

// MARK: - DuplicateGroup

/// CONTRACT-04: One group of records the daemon has identified as duplicates.
/// The UI surfaces `involvedRecordIDs` so the user can inspect which records
/// are involved, and `resolutionChoices` so only daemon-sanctioned options
/// are presented.
public struct DuplicateGroup: Sendable, Identifiable, Equatable {
    /// Stable within the session.
    public let id: UUID
    /// Daemon-supplied explanation of why these records are related.
    public let reason: String
    /// UUIDs of the records the daemon identified as duplicates.
    public let involvedRecordIDs: [UUID]
    /// The only legal resolution choices — provided by the daemon.
    public let resolutionChoices: [DuplicateResolutionChoice]

    public init(
        id: UUID,
        reason: String,
        involvedRecordIDs: [UUID],
        resolutionChoices: [DuplicateResolutionChoice]
    ) {
        self.id = id
        self.reason = reason
        self.involvedRecordIDs = involvedRecordIDs
        self.resolutionChoices = resolutionChoices
    }
}

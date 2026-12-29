import Foundation

// MARK: - ObsidianSyncStatus

/// CONTRACT-05: Nine distinct typed synchronization statuses reported by the daemon.
///
/// Requirement 4 (verbatim): Status distinguishes starting, scanning,
/// synchronizing, idle, waiting, paused, interrupted, blocked, and failed.
///
/// The model surfaces each case verbatim; it never collapses two daemon states
/// into one display state.
///
/// Critical: `.blocked` is structurally distinct from `.idle` — an unreachable
/// daemon or inaccessible vault MUST yield `.blocked`, never `.idle`
/// (requirement 8: unavailable daemon shown as blocked, not successful idle).
public enum ObsidianSyncStatus: Sendable, Equatable {
    /// The sync engine is initializing; not yet scanning.
    case starting
    /// The vault is being scanned to discover records (post-start, pre-sync).
    case scanning
    /// Actively transferring records. Progress is provided when the daemon
    /// supplies outstanding-work counts.
    case synchronizing(progress: ObsidianSyncProgress?)
    /// No work is currently outstanding. The checkpoint is provided when the
    /// daemon has a successful prior checkpoint on record.
    case idle(checkpoint: ObsidianCheckpoint?)
    /// Sync is scheduled but not yet due. The wakeup date is provided when
    /// the daemon reports one.
    case waiting(until: Date?)
    /// Sync has been deliberately paused by user or policy.
    case paused
    /// Sync was interrupted (e.g. network loss, system sleep). The daemon
    /// reports whether the interruption is retryable (requirement 6: retry
    /// offered only for retryable conditions).
    case interrupted(reason: String, retryable: Bool)
    /// The daemon is unavailable OR the vault is inaccessible. Must be
    /// surfaced as blocked — NOT as idle — satisfying requirement 8.
    case blocked(reason: String)
    /// A failure condition. The daemon reports whether it is retryable.
    case failed(reason: String, retryable: Bool)
}

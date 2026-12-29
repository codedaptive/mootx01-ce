// PersistedSyncState.swift
// The persisted Obsidian sync service state (obsidian-state.json).

/// Persisted sync service state (obsidian-state.json).
struct PersistedSyncState: Codable, Sendable {
    /// Whether the sync service is in the enabled state.
    var enabled: Bool
    /// ISO8601 timestamp of the last successful sync checkpoint (nil if never synced).
    var checkpointAt: String?
    /// Number of records in the vault at the last checkpoint (nil if never synced).
    var recordCount: Int?
    /// Reason code for an interruption (nil when not interrupted).
    var interruptedReason: String?
    /// Whether the interruption is retryable (nil when not interrupted).
    var interruptedRetryable: Bool?
}

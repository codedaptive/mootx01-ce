// RuntimePhase.swift
// The Obsidian coordinator's in-memory sync phase.

/// In-memory sync phase — not persisted, derives from service lifecycle.
///
/// The persisted state (enabled, interruptedReason) is authoritative across
/// restarts. The runtime phase tracks the current in-memory service state.
enum RuntimePhase: Sendable {
    /// Service is stopped (either disabled or not yet started).
    case stopped
    /// Service started; startup resync in progress.
    case starting
    /// Service running normally — no known error.
    case running
    /// Service stopped due to vault inaccessibility or error.
    case interrupted(reason: String, retryable: Bool)
}

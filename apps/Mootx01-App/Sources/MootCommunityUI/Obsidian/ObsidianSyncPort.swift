import Foundation

// MARK: - ObsidianSyncPort  (Obsidian Synchronization Controls)
//
// Feature-local presentation port. Lossless projection of CONTRACT-05.
//
// The production adapter is DaemonObsidianSyncPort. ObsidianSyncModel tests
// run against a fake daemon conformer in CommunityBoundaryTests/Obsidian/.
//
// FAIL-CLOSED rule (verbatim from the Community 1.1 requirements):
// "When required authority, policy, data, daemon availability, compatibility,
//  or recovery state cannot be proven, the operation does not proceed and does
//  not fall back to a less protected path."
//
// Nothing in this file reaches MootGateway, SQLite, PersistenceKit,
// LocusKit, or GeniusLocusKit. All business rules and state transitions are
// daemon-owned. Models render typed daemon state and submit typed requests;
// they never recompute daemon outcomes.

// MARK: - ObsidianSyncPort

/// Feature-local presentation port for Obsidian synchronization controls.
/// Lossless projection of CONTRACT-05.
///
/// The production conformer is DaemonObsidianSyncPort.
/// Models receive a conformer through injection and never construct one
/// themselves — no global/singleton writer.
///
/// All conformers must be `Sendable` so the model (a `@MainActor` class) can
/// hold and await them across isolation boundaries.
///
/// FAIL-CLOSED: when daemon state cannot be proven, the operation does not
/// proceed and does not fall back to a less-protected path. The port
/// communicates failure through typed outcomes, never through silent no-ops.
public protocol ObsidianSyncPort: Sendable {

    /// Load the daemon's current synchronization status.
    ///
    /// An unreachable daemon or inaccessible vault MUST yield `.blocked`,
    /// not `.idle`. Conformers must not substitute a synthesized idle when
    /// the daemon is unavailable (requirement 8).
    func loadStatus() async -> ObsidianSyncStatus

    /// Load the last successful checkpoint independently of the current sync status,
    /// so it is available in every non-idle status (CONTRACT-05 losslessness).
    ///
    /// Returns `nil` when no successful checkpoint exists (first-run case).
    /// An unreachable daemon MUST return `nil`, never a synthesized checkpoint.
    func loadLastCheckpoint() async -> ObsidianCheckpoint?

    /// Load the daemon's current vault authorization state.
    func loadAuthorizationState() async -> ObsidianAuthorizationState

    /// Present the vault picker and attempt authorization.
    ///
    /// The user may cancel or the daemon may deny the selection; both outcomes
    /// are typed and surfaced verbatim by the model (requirement 1).
    func selectVault() async -> VaultSelectionOutcome

    /// Request the daemon to enable synchronization.
    ///
    /// Fail-closed: if the daemon is unavailable or refuses, the model
    /// surfaces the failure and preserves the user's pending state.
    func enableSync() async -> ObsidianEnableOutcome

    /// Request the daemon to disable synchronization.
    ///
    /// The report distinguishes whether the daemon removed local data from
    /// whether it only stopped syncing (requirement 7).
    func disableSync() async -> ObsidianDisablementReport

    /// Request the daemon to retry a retryable failure or interruption.
    ///
    /// Must only be called when the current status is retryable. Conformers
    /// may return `.refused` if the status has changed since the UI loaded.
    func retrySync() async -> ObsidianRetryOutcome
}

import Foundation

// MARK: - ReviewCenterPort  (Complete Review Center)
//
// Feature-local presentation port. Lossless projection of CONTRACT-04.
//
// The production adapter is DaemonReviewCenterPort. ReviewCenterModel tests run
// against a fake daemon conformer in CommunityBoundaryTests/Review/.
//
// FAIL-CLOSED rule (verbatim from the Community 1.1 requirements):
// "When required authority, policy, data, daemon availability, compatibility,
//  or recovery state cannot be proven, the operation does not proceed and does
//  not fall back to a less protected path."
//
// Nothing in this file reaches MootGateway, SQLite, PersistenceKit,
// LocusKit, or GeniusLocusKit. The Community app is NOT an estate database
// owner; all business rules, duplicate decisions, and state transitions are
// daemon-owned. Models render typed daemon state and submit typed requests;
// they never recompute daemon outcomes.

// MARK: - ReviewCenterPort

/// Feature-local presentation port for the complete review center.
/// Lossless projection of CONTRACT-04.
///
/// The production conformer is DaemonReviewCenterPort.
/// Models receive a conformer through injection and never construct one
/// themselves — no global/singleton writer.
///
/// All conformers must be `Sendable` so the model (a `@MainActor` class) can
/// hold and await them across isolation boundaries.
///
/// FAIL-CLOSED: when daemon state cannot be proven, the operation does not
/// proceed and does not fall back to a less-protected path. The port
/// communicates failure through typed outcomes, never through exceptions or
/// silent no-ops.
public protocol ReviewCenterPort: Sendable {

    /// Load the dashboard: which modes are available, due, in-progress,
    /// completed, or blocked. The daemon is the sole source of this state;
    /// the model renders it without re-deriving any status itself.
    func loadDashboard() async -> ReviewDashboardState

    /// Load or reconnect to a review session for the given kind.
    ///
    /// Reconnect: if an in-progress session already exists for this kind, the
    /// daemon returns the SAME canonical session (same id, same status), not a
    /// new one. This satisfies requirement 7 (interrupted-session restoration).
    func loadSession(kind: ReviewSessionKind) async -> ReviewSessionResult

    /// Apply an action within a session. The outcome is always the daemon's
    /// authoritative result — never inferred by the model.
    func applyAction(_ actionID: UUID, in sessionID: UUID) async -> ReviewActionOutcome

    /// Reverse a previously applied action.
    ///
    /// Fail-closed: if the daemon no longer reports reversal available, the port
    /// returns `.refused` rather than attempting a silent no-op.
    func reverseAction(_ actionID: UUID, in sessionID: UUID) async -> ReviewActionOutcome

    /// Submit a duplicate group resolution using a daemon-approved choice.
    /// Submitting a choice not in `DuplicateGroup.resolutionChoices` is a
    /// protocol violation; conformers may return `.refused` in that case.
    func resolveGroup(
        _ groupID: UUID,
        choiceID: UUID,
        in sessionID: UUID
    ) async -> ReviewActionOutcome

    /// Record the session as complete and collect the daemon's receipt.
    func completeSession(_ sessionID: UUID) async -> ReviewCompletionResult
}

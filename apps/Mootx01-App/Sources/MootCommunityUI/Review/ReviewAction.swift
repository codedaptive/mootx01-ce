import Foundation

// MARK: - ReviewAction

/// CONTRACT-04: A proposed action within a session.
///
/// The model shows `expectedEffect` BEFORE asking the user to confirm, so
/// the user always knows what will happen. Reversibility is daemon-reported
/// per-action and per-application — the model never infers it.
public struct ReviewAction: Sendable, Identifiable, Equatable {
    /// Stable within the session and across reconnects.
    public let id: UUID
    /// Daemon-supplied description of what this action will do. Shown in the
    /// UI before the user confirms, satisfying the "explain effect first" rule.
    public let expectedEffect: String
    /// Whether the daemon marks this action as reversible in general.
    public let isReversible: Bool
    /// Whether the daemon currently says reversal is available for this action.
    /// Changes after application — the model re-reads from the session state
    /// rather than inferring availability itself.
    public let reversalAvailable: Bool

    public init(
        id: UUID,
        expectedEffect: String,
        isReversible: Bool,
        reversalAvailable: Bool
    ) {
        self.id = id
        self.expectedEffect = expectedEffect
        self.isReversible = isReversible
        self.reversalAvailable = reversalAvailable
    }
}

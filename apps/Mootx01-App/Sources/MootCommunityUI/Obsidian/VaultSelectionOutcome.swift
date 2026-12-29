import Foundation

// MARK: - VaultSelectionOutcome

/// CONTRACT-05: The outcome of a user-initiated vault selection operation.
///
/// The daemon (or OS authorization broker) is the authority on whether a
/// vault location was accepted. Cancelled and denied are structurally
/// distinct so the model can surface accurate feedback.
public enum VaultSelectionOutcome: Sendable, Equatable {
    /// The user selected a vault and the daemon accepted the authorization.
    case selected(vaultURL: URL, displayName: String)
    /// The user dismissed the picker without selecting a vault.
    case cancelled
    /// The selection was denied (e.g. authorization refused, path invalid).
    case denied(reason: String)
}

import Foundation

/// One entry on the operator's list of vault imports to look at
/// (`VaultResidentService.blockedImports`), with its `reason`. Only a screen
/// rejection holds export to its path; a note imported without a usable stamp
/// holds nothing. This is not a conflict record. Each event is recorded once,
/// with its path and detection time only, never the note text, and the list is
/// never cleared automatically.
public struct BlockedVaultImport: Sendable, Equatable {
    /// Vault-relative path of the note (e.g. "Projects/Sprint.md").
    public let vaultPath: String
    /// When the resident detected the event.
    public let detectedAt: Date
    /// Why the note is on the list.
    public let reason: BlockedVaultImportReason

    /// Record a note's path, detection time and reason without retaining its text.
    public init(vaultPath: String, detectedAt: Date, reason: BlockedVaultImportReason = .screenRejected) {
        self.vaultPath = vaultPath
        self.detectedAt = detectedAt
        self.reason = reason
    }
}

import Foundation

/// A vault deletion that was detected but not applied to the estate.
/// The resident service reports these rather than auto-erasing estate content
/// (vault deletions are never authoritative over the estate per policy).
public struct BlockedVaultDeletion: Sendable, Equatable {
    /// Vault-relative path that was removed from the vault.
    public let vaultPath: String
    /// When the deletion was detected.
    public let detectedAt: Date

    public init(vaultPath: String, detectedAt: Date) {
        self.vaultPath = vaultPath
        self.detectedAt = detectedAt
    }
}

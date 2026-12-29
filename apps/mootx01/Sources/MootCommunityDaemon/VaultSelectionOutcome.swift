// VaultSelectionOutcome.swift
// Result of moot_community_obsidian_select_vault (CORE-06); wire discriminator "outcome".

/// Result of moot_community_obsidian_select_vault.
///
/// Discriminator: "outcome" (contract spec VaultSelectionOutcome).
public enum VaultSelectionOutcome: Sendable {
    /// Vault selected successfully. vaultURL is the resolved file URL.
    case selected(vaultURL: String, displayName: String)
    /// Vault could not be selected (bookmark invalid, not a directory, etc.).
    case denied(reason: String)
}

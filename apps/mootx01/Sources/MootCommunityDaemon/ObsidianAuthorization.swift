// ObsidianAuthorization.swift
// Authorization state of the Obsidian vault (CORE-06); wire discriminator "state".

/// Authorization state for the Obsidian vault.
///
/// Discriminator: "state" (contract spec ObsidianAuthorization).
public enum ObsidianAuthorization: Sendable {
    /// No vault has been selected. The user must call obsidian_select_vault first.
    case missing
    /// Vault is selected and authorization is current.
    case valid(vaultURL: String, displayName: String)
    /// Vault was previously authorized but authorization needs renewal.
    case needsRenewal(vaultURL: String, displayName: String, reason: String)
}

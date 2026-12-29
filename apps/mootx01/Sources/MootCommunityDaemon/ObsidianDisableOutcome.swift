// ObsidianDisableOutcome.swift
// Result of moot_community_obsidian_disable (CORE-06); wire discriminator "outcome".

/// Result of moot_community_obsidian_disable.
///
/// Discriminator: "outcome" (contract spec ObsidianDisableOutcome).
/// disabledOnly: vault content preserved (the policy per disable-preserves-content).
/// disabledAndRemoved: vault content removed (reserved for explicit remove path).
public enum ObsidianDisableOutcome: Sendable {
    /// Service disabled; vault content preserved on disk.
    case disabledOnly
    /// Service disabled; vault content removed from disk.
    case disabledAndRemoved
    /// Disable failed with an unexpected error.
    case failed(reason: String)
}

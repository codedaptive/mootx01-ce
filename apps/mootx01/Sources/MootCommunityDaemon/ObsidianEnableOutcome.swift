// ObsidianEnableOutcome.swift
// Result of moot_community_obsidian_enable (CORE-06); wire discriminator "outcome".

/// Result of moot_community_obsidian_enable.
///
/// Discriminator: "outcome" (contract spec ObsidianEnableOutcome).
public enum ObsidianEnableOutcome: Sendable {
    /// Service was successfully enabled.
    case enabled
    /// Enable was refused (e.g. no authorization).
    case refused(reason: String)
    /// Enable failed with an unexpected error.
    case failed(reason: String)
}

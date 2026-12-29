// ObsidianRetryOutcome.swift
// Result of moot_community_obsidian_retry (CORE-06); wire discriminator "outcome".

/// Result of moot_community_obsidian_retry.
///
/// Discriminator: "outcome" (contract spec ObsidianRetryOutcome).
public enum ObsidianRetryOutcome: Sendable {
    /// Service restarted successfully after a retryable interruption.
    case restarted
    /// Retry refused (e.g. the prior state was not retryable).
    case refused(reason: String)
    /// Retry failed with an unexpected error.
    case failed(reason: String)
}

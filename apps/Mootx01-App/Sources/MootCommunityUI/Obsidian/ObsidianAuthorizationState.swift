import Foundation

// MARK: - ObsidianAuthorizationState

/// CONTRACT-05: Daemon-reported authorization state for the configured vault.
///
/// The model renders this state directly — it never infers authorization
/// validity from any other source (no filesystem checks, no cached credentials).
public enum ObsidianAuthorizationState: Sendable, Equatable {
    /// A vault is configured and access is currently authorized.
    case valid(vaultURL: URL, displayName: String)
    /// No vault has been selected. The user must pick one before sync is possible.
    case missing
    /// A vault is configured but authorization has lapsed or been revoked.
    /// The user must re-authorize (or replace) this vault before sync resumes.
    case needsRenewal(vaultURL: URL, displayName: String, reason: String)
}

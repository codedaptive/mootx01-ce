// PersistedAuthorization.swift
// The persisted Obsidian authorization (obsidian-authorization.json).

import Foundation

/// Persisted Obsidian authorization state (obsidian-authorization.json).
struct PersistedAuthorization: Codable, Sendable {
    /// Estate that granted this authorization. Authorization never crosses estates.
    var estateID: UUID
    /// Resolved file URL as a string ("file:///path/to/vault").
    var vaultURL: String
    /// Human-readable vault display name.
    var displayName: String
    /// Base64-encoded bookmark bytes, exactly as received (a plain bookmark or
    /// the UTF-8 file URL; see BOOKMARK HANDLING DECISION in
    /// CommunityObsidianCoordinator+Authorization.swift).
    var bookmarkData: String
    /// Whether the authorization needs renewal (vault inaccessible, permission revoked).
    var needsRenewal: Bool
    /// Reason code for renewal requirement (only when needsRenewal = true).
    var renewalReason: String?
}

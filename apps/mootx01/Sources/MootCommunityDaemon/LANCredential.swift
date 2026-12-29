// LANCredential.swift
// The LAN bearer token and its expiry.

import Foundation

// MARK: - Credential

/// A bearer token with an expiry date.
///
/// The token is a UUID string minted at lan_start. The expiry window is
/// `tokenValiditySeconds` (24 hours by default; overrideable in tests via
/// the coordinator's `tokenValiditySeconds` property).
struct LANCredential: Sendable {
    let token: String
    let expiresAt: Date

    /// True while the current date is before the expiry.
    func isValid(at now: Date) -> Bool { now < expiresAt }

    var authenticationState: LANAuthentication {
        isValid(at: Date()) ? .valid : .expired
    }
}

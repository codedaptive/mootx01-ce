// FirstPartyChallenge.swift

/// An outstanding challenge. Single-use and short-lived.
struct FirstPartyChallenge: Sendable {
    let sessionIdentifier: [UInt8]
    let clientNonce: [UInt8]
    let serverNonce: [UInt8]
    let transcript: [UInt8]
    let issuedAt: UInt64
    let idleExpiry: UInt64
    let absoluteExpiry: UInt64
    /// Wall-clock second after which this challenge is dead regardless of use.
    let expiresAt: UInt64
}

// FirstPartySession.swift
import AriaMCPWire
import ServingLib

/// A live authenticated session.
struct FirstPartySession: Sendable {
    let sessionKey: [UInt8]
    let issuedAt: UInt64
    let absoluteExpiry: UInt64
    /// Refreshed ONLY by an accepted authenticated request, so a stream of
    /// rejected requests cannot hold a session open.
    var idleExpiry: UInt64
    var replay: ReplayWindow
    /// The generation pair this session was minted under. A change to either
    /// revokes it.
    let credentialGeneration: UInt64
    let descriptorGeneration: UInt64
    /// Set only by an authenticated control frame; a session can narrow but
    /// never widen its recall authority.
    var restrictsRecallToExportable: Bool
}

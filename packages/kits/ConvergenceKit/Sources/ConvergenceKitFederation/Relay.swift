// Relay.swift
//
// The transport protocol for federated sync.

import Foundation

// MARK: - Relay protocol

/// Transport for federated sync. The engine sees only this protocol;
/// `FederationRelay` (in-process), `HostedRelay` (HTTPS) and `LANRelay`
/// conform.
public protocol Relay: Sendable {
    /// Deliver a signed envelope to a recipient's inbox.
    ///
    /// Throws on transport failure; `push()` then keeps the entries in
    /// `_fed_outbox` for the next push.
    func send(to recipient: Data, message: SignedEnvelope) throws
    /// Drain (and clear) the recipient's pending inbound envelopes.
    func drain(for recipient: Data) -> [SignedEnvelope]
}

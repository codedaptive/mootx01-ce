// LANRelay+Relay.swift — ConvergenceKitFederation
//
// LANRelay's Relay operations: send(to:message:) and drain(for:) through the transport.

import Foundation
import MootProductIdentity
import ConvergenceKit
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.LANRelay"
)

extension LANRelay {
    // MARK: Relay.send

    /// Deliver a signed envelope to a peer's inbox over the LAN transport.
    ///
    /// Throws on transport failure or TLS rejection (unknown peer key).
    /// When `send` throws, the durable outbox retains the record for the next
    /// push() cycle's retry.
    public func send(to recipient: Data, message: SignedEnvelope) throws {
        do {
            try transport.send(to: recipient, message: message)
            logger.debug("lan-relay: sent envelope to \(recipient.prefix(4).hex, privacy: .public)…")
        } catch let err as SyncError {
            throw err
        } catch {
            // Wrap unexpected transport errors as transportFailure.
            throw SyncError.transportFailure(detail: "LAN send failed: \(error.localizedDescription)")
        }
    }

    // MARK: Relay.drain

    /// Drain (and clear) the transport's receive buffer for a recipient.
    ///
    /// Non-throwing: the transport returns `[]` on network errors. At-least-once
    /// delivery comes from the durable outbox retrying on the next push() cycle.
    public func drain(for recipient: Data) -> [SignedEnvelope] {
        let received = transport.drain(for: recipient)
        if !received.isEmpty {
            logger.debug("lan-relay: drained \(received.count) envelope(s) for \(recipient.prefix(4).hex, privacy: .public)…")
        }
        return received
    }
}

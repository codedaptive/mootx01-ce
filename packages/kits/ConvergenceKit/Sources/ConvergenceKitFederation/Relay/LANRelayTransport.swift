// LANRelayTransport.swift — ConvergenceKitFederation
//
// The injectable transport seam that LANRelay delegates send, drain and close to.

import Foundation

// MARK: - LANRelayTransport (seam)

/// Injectable transport for LANRelay.
///
/// Production conformers are supplied by the caller (none ships in the kit).
/// See LANRelayIdentityFactory.swift for the identity-bound cert and LANRelayTLSConfig+NWParameters.swift for the verifier.
///
/// Test conformer: `FakeLANRelayTransport` (in-memory loopback, no sockets —
/// lives in the test target). Tests drive the full relay contract without any
/// real socket I/O.
///
/// - Note: The transport owns the outbound send path. Inbound envelopes
///   are read back through `drain(for:)`.
public protocol LANRelayTransport: Sendable {

    /// Send a signed envelope to a peer identified by `peerPublicKey`.
    ///
    /// The transport establishes (or reuses) a TLS connection to the peer's
    /// listening port and writes the framed envelope.
    ///
    /// - Throws: `SyncError.peerUnreachable` when the peer's TLS certificate
    ///   fingerprint is not in `_fed_peers` (unknown key).
    ///   `SyncError.transportFailure` on network errors.
    func send(to peerPublicKey: Data, message: SignedEnvelope) throws

    /// Drain all received envelopes for `recipientPublicKey` from the
    /// transport's inbound buffer.
    ///
    /// NON-THROWING: network errors return `[]` so the engine's pull cycle
    /// degrades gracefully. At-least-once is preserved by the durable outbox
    /// retrying on the next push() cycle.
    ///
    /// In `FakeLANRelayTransport` the buffer is populated by `send(to:message:)`
    /// routing to the same dict.
    func drain(for recipientPublicKey: Data) -> [SignedEnvelope]

    /// Close the transport's outbound channel.
    ///
    /// After `close()` returns, any call to `send(to:message:)` MUST throw
    /// (`SyncError.peerUnreachable` or `SyncError.transportFailure`) so the
    /// engine's push cycle retains outbox entries rather than delivering.
    ///
    /// Default implementation is a no-op. A production conformer overrides it to
    /// cancel its connection; a test conformer that verifies session-end
    /// determinism overrides it to set a closed flag. `LANRelay.closeChannel()`
    /// is the session-end call site, and its doc gives the ordering.
    func close()
}
